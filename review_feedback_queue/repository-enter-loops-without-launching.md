# Enter in the Repository field never launches and picks repositories the user did not point at

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user types acme/api in Repository and presses Enter, which chooses it. The form is complete, so they press Enter
again, as they would in Folder or Name. Instead of launching, the suggestion list opens. Another Enter closes it,
chooses a repository again and sends the Folder line back to "Resolving checkout folder…". This goes on for ever without
a word. In an empty field, Enter with the list open chooses the most recent repository even though no row is
highlighted, so a stray key press picks something the user never pointed at.

## Details

`repository_enter` (crates/gui/farhelm-gui/src/launcher/view/checkout.rs:738-754) opens the list when it is closed. When
it is open, it takes the highlighted row, or the first row if none is highlighted. `choose_repository`
(crates/gui/farhelm-gui/src/launcher/draft.rs:1346) then counts as a new choice, so the folder preview is requested
again. The function's comment says that Enter never launches here because choosing and launching were separate keys in
the old field.

In the folder list, a row is highlighted before Enter can take it, and Enter otherwise launches (R-9XP79). A fix does
the same for Repository: once a repository is chosen and no row is highlighted, Enter presses Launch. When Enter would
take the first row, that row is drawn as highlighted. A typed valid repository can keep its first Enter as the choice.

R-YPHS5 lists the controls whose Enter launches and those with rules of their own. Repository is missing from both, so
the rule needs an addition whichever way this is decided.

Confidence: confirmed from source; not run. Suggested bucket: other, because Tab to Launch or a click works.

This entry came from the whole-product user-experience review.
