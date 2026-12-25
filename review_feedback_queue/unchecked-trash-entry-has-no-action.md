# A trash entry that cannot be checked can only be cleared by deleting the host's whole trash

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user moves the checkout folder to a bigger disk. The old trash entries on that host then appear as unchecked, each
with a path and a reason such as "left untouched: identity mismatch ... refusing to act on an object the row does not
own". They have no Delete or Dismiss. The only thing that clears them is Delete all on that host, which also permanently
deletes the checkouts the user wants to keep. Until then the Trash button keeps saying that something could not be
checked.

## Details

Unchecked entries are drawn as text without a control (`crates/gui/farhelm-gui/src/trash/dialog.rs:909-917`).
`entry_target` (`trash/listing.rs:417-438`) does not select them; `batch` (`:455-487`) does. Any such entry marks the
totals partial and changes the button's words.

The host would accept one of them alone: for a missing or replaced folder it drops only its own record (`should_forget`,
`crates/farhelm-supervisor/src/checkout_trash.rs:407-431`). The reasons come from `working_copies.rs:333-406` and are
written for a developer.

A fix gives each unchecked entry its own "Forget, leave the folder" action and rewords the reasons.

Confidence: confirmed from source.

Suggested bucket: `other`. The situation is uncommon and Delete all warns that work is lost.

Possible cover: `R-P2QSB` and `R-W8JGC` say that such records can be discarded without touching a replacement folder.
Neither says that this may cost the other checkouts.

This came from the whole-product user-experience review, by reading source. Nothing was run. The defect is still there
on main at f3cacd97a.
