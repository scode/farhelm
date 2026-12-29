# Model and Effort menu items have no hover or keyboard focus help

Reviewed commit: 4b02c4be41330d8b0a7826b3688bebac1d284fa6

## TLDR

Model and Effort menu items have no hover or keyboard focus help

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review model/l13 at `crates/gui/farhelm-gui/src/direct_agent/view/settings_menu.rs:743–848`.

crates/gui/farhelm-gui/src/direct_agent/view/settings_menu.rs:743–848 Rows supply only a label, status, highlight and
activation handlers. The footer at 900–914 and 1014–1038 gives generic menu instructions. It does not follow or describe
the highlighted item. focus.rs:1612–1619 tracks the button without installing help.
CONTRACT/desktop-chrome-and-ui.md:838–853,873–879 requires help even on plain-word controls, except row actions with
their own description. These rows have none. Check a focused or hovered ordinary model row against R-4J7VJ and R-04M12.
Attach choice-specific help through the shared placement mechanism, including the effect on the next turn where
applicable.

Reviewer priority — other, missing guidance and keyboard discoverability Confidence: confirmed by source inspection
only.
