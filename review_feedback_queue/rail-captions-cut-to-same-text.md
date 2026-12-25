# Similar host names look the same on the narrow sidebar

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user adds gpu-box-1 and gpu-box-2. The sidebar starts narrow and shows two identical clouds with captions cut to
about "gpu-bo…". To filter by one, or to see which of them has the red dot, they have to hover over each. Numbered
machines and bare addresses are ordinary names.

## Details

The caption is the short name in a box 40 pixels wide at a text size of 10, cut at its end
(`crates/gui/farhelm-gui/src/session_list/host_rail.rs:125-126`, 888-898). About seven characters fit, by estimate from
the sizes. Every remote host without a chosen look gets the cloud in the default color
(`crates/farhelm-helm/src/store.rs:1526-1531`).

Ways out are the expanded sidebar, an alias, or another icon or color in Host settings. Fix: keep the end of a cut
caption, or the part that differs from the other hosts. Giving a new remote host a color that no other host uses would
help too.

Bucket: `other`. It is common with several hosts, but hovering or expanding the sidebar settles it.

Confidence: confirmed from source for the width, the cut and the default look. The cited code is unchanged on main at
`f3cacd97a`.

Possible cover: R-XXTAK (caption truncated to the rail), R-2W26P (the cloud is the default) and R-G048R (short names may
coincide) specify it. None accepts hosts that look alike.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.
