# A host re-pick can release a folder binding without choosing the replacement installation

Reviewed commit: a3eaaf4fdf311f01ccdec8c988f5dd66703f5a3b

## TLDR

Likely, based on source inspection. Returning to the same host through its menu can let a folder chosen on the old
machine launch on a replacement without warning.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `folders-1/l11` at `crates/gui/farhelm-gui/src/launcher/view/host_picker.rs:304`.

Commit `a3eaaf4fdf311f01ccdec8c988f5dd66703f5a3b` extends existing host selection to restore the saved folder.

crates/gui/farhelm-gui/src/launcher/view/host_picker.rs:87-105,693-697 captures only registry ID. Lines 304-325 resolve
it live. In launcher/draft.rs:1214-1228,1613-1616 this restores any saved host folder, clears a touched folder’s install
even for the same ID, and returns. A replacement push before the click is indistinguishable. Even selecting the same
installation before a later replacement removes the guard at draft.rs:1301-1306. Compare R-EJQPF in
CONTRACT/launcher-flow.md:275-281, which requires choosing again once the row changes. Carry the presented installation
through selection, refuse stale selections and keep an existing binding on reselecting its original installation. Verify
by tracing a recent folder through New environment and back via that host option, with adoption before or after
selection. Further source check: launcher/environment_tests.rs:201-217 and draft_tests.rs:1232-1237 intentionally allow
a fresh pick after a move. Neither can distinguish an old choice, since choose_host takes only an ID and a folder. The
search route has the same issue (view/search.rs:154-166,396-405,591,974 compares a host by ID only). The strongest case
is a pick presented before replacement and processed after it. An ordinary deliberate choice after replacement is
outside this finding. Scope refinement: view.rs:2847-2858 renders the host picker in an environment.
view/host_picker.rs:410-418 keeps the active choice through pushes. environment_tests.rs:193-196 explicitly calls an
intentional host re-pick a release. Exclude an intentional pick before a future adoption from the defect. The verified
mismatch is resolving an old displayed choice after the row has changed. The callback and loss of binding are confirmed
in source, with event ordering conditional and no runtime observation.

Suggested bucket: high, agent may start in another machine’s same-named directory.

Confidence: likely, depends on overlapping replacement and host choice, source only.

Possible cover: R-EJQPF permits a deliberate new host choice after replacement. R-DT3YT describes direct requests, this
picker edits the draft.

Proposed drop: none
