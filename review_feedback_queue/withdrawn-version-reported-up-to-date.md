# A withdrawn version is called 'Up to date', with no advice what to do

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When a release turns out to harm users, the maintainer can withdraw it. People who already run it get a small warning
mark beside the version number. If they hover over it, they read that it was withdrawn and why, but not whether to stop
using it or wait. If they check for updates, Farhelm says that it is up to date and that this same version is the latest
release.

## Details

The readout puts the reason in front of the ordinary text and sets the warning mark
(`crates/farhelm-desktop/src/updater.rs:538-556`). Nothing else shows the withdrawal: no notice, no dialog and no line
in Settings. While the site still names the withdrawn release as the latest, a check finds nothing newer and reports
`Up to date`. When a safe release exists, the ordinary update solves it.

To verify, read the readout and follow a check whose latest release equals the running one.

Fix: show a notice once for each withdrawn version. End the text with a next step, for example that no fixed version is
out yet and that Farhelm will offer it when it is. In this state answer a check with `No fixed version yet`.

Confidence: confirmed from source. That the site can keep naming a withdrawn release follows from the updater's own
handling of that case; how releases are run in practice was not checked.

Suggested bucket: `other`. Rare, but it is the one message meant to protect users from a harmful release, so it is close
to `high`.

Possible cover: R-DP6FW specifies the warning on the version with the maintainer's reason. It does not mention the
missing advice or the contradicting answer.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
