# Setting up a Mac says that automatic startup 'is unverified', which the user cannot interpret

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Before setting up a remote Mac the user reads, in small grey text under one step, 'Runs now and restarts after a crash.
After a reboot, choose Update in the host menu to start it. Automatic startup at screen login is unverified.' They
cannot tell who failed to verify what, or whether something is wrong with their Mac. The part that matters, that Farhelm
there does not come back by itself after a reboot, is easy to miss and is not repeated when the host is later
unreachable.

## Details

The text is the explanation of the `StartLaunchAgent` step (`crates/farhelm-helm/src/provisioning/plan.rs:391-396`).
`crates/gui/farhelm-gui/src/hosts/setup.rs` draws it as a step's small explanation. The open row leaves out ordinary
explanations (`crates/gui/farhelm-gui/src/hosts/progress.rs`, `Surface::lines`), so with 'set up without asking' on it
is seen only in the hover card.

Verify: read the string and where it is drawn. Fix: say 'Farhelm on this Mac does not start again after a reboot. Choose
Update in the host's menu to start it.' as a visible note, and drop the sentence about what is unverified.

Suggested bucket: `other`, because only remote Macs are affected and the needed step is named once.

Confidence: Confirmed from source.

Possible cover: R-N565P and the supported-setup rules record as a known gap that starting at login is unverified. That
covers the behavior and not these words to the user.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
