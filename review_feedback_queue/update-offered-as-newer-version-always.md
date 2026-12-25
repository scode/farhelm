# Update promises a newer version on hosts that already have it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A careful user opens the menu of a connected host, reads "Update: Install the newer Farhelm version" and concludes that
the host is behind. The run installs the same version again and restarts Farhelm there, and the offer is still in the
menu afterwards. A user with a Mac that has restarted sees the same words, has nothing newer to install, and passes over
the one command that would bring the host back.

## Details

`offers` makes Update available on any idle remote host that is not too new, suspended, stopped or being deleted
(`crates/gui/farhelm-gui/src/hosts/offers.rs:599-611`), whatever its version. The description and the help have one
wording for all of them (`crates/gui/farhelm-gui/src/hosts/offers.rs:506-521`). The service restart that a run may
include is not mentioned.

Fix: word it by state. "Install the newer Farhelm version" when the host is behind, "Reinstall this version" when it is
not, and "Install and start Farhelm" when the host was reached but Farhelm did not answer there.

Bucket: `other`. The words are wrong and can cause a needless run.

Confidence: confirmed from source. The cited code is unchanged on main at `f3cacd97a`.

Possible cover: R-CCWQD (`CONTRACT/hosts-ui.md`) says that an available Update does not mean that the host needs one. It
concerns the badge and the attention list, not these words.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.
