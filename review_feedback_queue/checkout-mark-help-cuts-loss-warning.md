# The checkout mark's hover help can be cut before it says that unpushed work is deleted

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user with a session in a sandbox hovers over the branch mark to learn what deleting the session does to the checkout.
The card starts with the repository, the path and the session's folder. With paths of ordinary length the explanation
then does not fit and stops at "permanently deletes all", without "checkouts and unpushed work inside it" and without a
sign that more follows.

## Details

`checkout_mark` (`crates/gui/farhelm-gui/src/session_pane/details.rs:451-483`) builds one sentence from the repository,
its path, sometimes the session folder, and then the rule, and passes it as `HoverHelp::sentence`.
`layers/tooltip.rs:1015-1023` cuts that form at eight lines. The launcher's Replace with form draws the same mark
(`launcher/view/checkout.rs:900`).

A fix uses `HoverHelp::paragraphs`, which is not cut and which other help with an important ending already uses, or puts
the consequence first.

Confidence: likely. The unverified premise is the line count: nine lines for a session in a subfolder and eight without
one, computed from font widths and not rendered.

Suggested bucket: `other`. The Delete question also says that files are permanently deleted.

Possible cover: `R-AVV1M` specifies the eight-line cut, and `R-VVCRW` says that help whose closing sentences matter uses
paragraphs, which this does not follow.

This came from the whole-product user-experience review, by reading source. Nothing was run. The defect is still there
on main at f3cacd97a.
