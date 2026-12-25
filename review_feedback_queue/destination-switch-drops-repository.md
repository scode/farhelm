# Switching from Managed checkout to Folder and back forgets the chosen repository

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user has chosen acme/service under Managed checkout, clicks Folder to look at the alternative and clicks Managed
checkout again. Repository is now empty and Launch refuses. The other direction works: the folder is still there after a
look at Managed checkout. In a Clone it is worse, because the form had filled in the repository from the original
session. The user never chose it, and now has to remember and type it.

## Details

`choose_destination` (crates/gui/farhelm-gui/src/launcher/draft.rs:1304) removes the checkout choice for Folder and
creates an empty one for Managed checkout. The folder draft is kept in a separate field and survives. The handler in the
view (crates/gui/farhelm-gui/src/launcher/view/checkout.rs:784) restores nothing. In a Clone the default name derived
from the source also returns only when its repository is chosen again.

A fix keeps the last checkout choice aside while Folder is selected and brings it back on return, then asks for a fresh
folder preview.

R-RQJD1 says that leaving checkout mode restores the earlier folder. R-6F4CH says that choosing the source's repository
again in a Clone restores the default name. Neither asks for the repository to be dropped, and both stay true with this
fix.

Confidence: confirmed from source; not run. Suggested bucket: other, because it is one short value and the empty field
is visible at once.

This entry came from the whole-product user-experience review.
