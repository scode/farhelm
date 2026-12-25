# A working container image is refused once it is a day old and cannot be renewed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user launches a container session each morning. One day a package server is down. The image on the host is 25 hours
old and works, but Farhelm insists on renewing it first, the renewal fails, and the launch fails. Had they tried two
hours earlier, the same image would have been used. They cannot choose to use it anyway.

## Details

Bucket: `other`. It needs an outage at the wrong time, and then blocks launching with that recipe until the outage ends.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

`fresh_image` (`crates/farhelm-helm/src/environment/podman/build.rs:735-770`) refuses an image older than 86,400 seconds
(`crates/farhelm-helm/src/environment/recipes.rs:501`), and `ensure_prepared`
(`crates/farhelm-helm/src/environment/podman.rs:1354`) returns the renewal's error. It never falls back to the older
image.

Fix: when renewal fails and the older image matches the recipe, launch from it and say so, or offer 'Use the image from
yesterday'. An image made from an older version of the recipe must still be refused.

Confidence: confirmed from source, and unchanged on the main branch checked while recording.

Possible cover: R-CNX5B, R-R00XY and R-VY8PB specify the one-day limit and the renewal. None gives a reason or says that
a refused launch is accepted, so a fix changes those rules.
