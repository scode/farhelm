# A host's setup steps can be folded but not opened again, and a failed run cannot be put away

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

While a host is being set up, its row shows the steps with a Collapse button. After pressing it there is no control on
that row to see the steps again; only the Details switch, which opens every host, brings them back. The opposite holds
for a failure: its block stays open in the list until another run replaces it, also when the user has read it and
decided to leave the host for later.

## Details

`fold()` (`crates/gui/farhelm-gui/src/hosts/progress.rs:132-140`) only ever sets `folded`. `disclosed()`
(`crates/gui/farhelm-gui/src/hosts.rs:477-490`) opens a row for the Details switch, an unfolded running setup, or a
failed run. Collapse is drawn only while the row is open for a running run (`crates/gui/farhelm-gui/src/hosts.rs`, about
1047 to 1058). A test in `crates/gui/farhelm-gui/src/hosts/tests.rs` (about 934) pins that a failure cannot be folded.

Hovering the row's status shows the steps in a card, which helps mouse users with the first half. Verify: read the three
places. Fix: a control that both folds and unfolds the row, and a way to dismiss a finished failure.

Suggested bucket: `other`, because there are workarounds and nothing is lost.

Confidence: Confirmed from source.

Possible cover: R-ZCG2R and R-7RRYK say when a row opens and when Collapse shows. They do not accept that there is no
way back.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
