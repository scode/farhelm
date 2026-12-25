# The approval card's counter says 1 of N whichever request is open

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Three requests wait. The user opens the third one from the list below the card. The card changes, but its corner still
says "1 of 3 waiting", which reads as "you are on the first of three". The user may think that the press did not take.
With one request the card says "1 of 1 waiting", which tells them nothing.

## Details

Bucket: `other`. A confusing label with no further effect.

`count` formats a literal 1 (`crates/gui/farhelm-gui/src/approvals/model.rs:52-55`), and the header draws it
(`approvals/card.rs:255-262`). A fix shows only the total ("3 waiting"), or the real position, and may leave it out for
a single request.

Confidence: confirmed from source.

Coverage: `R-8H1WV` says that the card shows how many requests wait. It does not specify these words.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
