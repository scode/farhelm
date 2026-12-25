# A refused checkout folder save keeps its error on the form after switching to another host

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A host has no checkout folder yet. The user types "projects" in the setup field and saves, and the save is refused
because the path is not absolute. The user then picks another host that has its own checkout folder. The setup field
goes away, but the error about "projects" stays, while the Folder line below shows a good path and Launch works. It
looks as if the second host had a problem. There is no way to dismiss the error, and with the field gone there is no
next save that would clear it.

## Details

`checkout_setup` (crates/gui/farhelm-gui/src/launcher/view/checkout.rs:953-972) draws the last refusal whenever the
field is not needed and no new environment is chosen. It does not check which host was chosen when the save was refused.
The refusal lives in the shared field (crates/gui/farhelm-gui/src/settings/checkout_field.rs), which keeps it until the
next save starts. The alert is built without an action. Choosing Folder hides it, and returning to Managed checkout
shows it again.

A fix remembers the host the save was made on and draws the refusal only while that host is chosen, or clears it when
the user picks another host.

R-S17GV says that a refusal stays visible even if the field goes away. It does not say what should happen when the user
picks another host, and the test crates/gui/farhelm-gui/src/launcher/checkout_tests.rs
`a_stale_inline_checkout_save_refreshes_the_preview_and_keeps_the_refusal` pins it for one host only. A fix has to keep
that case.

Confidence: confirmed from source; not run. Suggested bucket: other, because it misleads but blocks nothing.

This entry came from the whole-product user-experience review.
