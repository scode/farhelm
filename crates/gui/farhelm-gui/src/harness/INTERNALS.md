# Per-harness answers in the GUI: internals

Rules for changing the GUI's per-harness answers. The repository-wide rule on exhaustive per-harness dispatch lives in
the root INTERNALS; `docs/harness-marks.md` holds the procedure for mark geometry.

## Summary

- R-1BHCK: OMP's session row mark is OMP's own block-style pi, which cannot read as Pi's "P" at sidebar size.

## Rules

### R-1BHCK: OMP's mark is not Pi's

OMP's session row mark is OMP's official block-style pi, drawn by `crates/gui/farhelm-gui/src/marks.rs` (`OMP_PI`: the π
path from OMP's favicon with its background tile dropped, three axis-aligned rectangles that stay sharp at 12 pixels;
source and license in `THIRD_PARTY_NOTICES.md`, "OMP sidebar mark"). It sits beside Pi's pixel-grid "P" with a detached
dot, and the two marks must stay distinct at sidebar size; a change to either mark keeps that.

Why: OMP's own mark identifies the harness, and its shape already cannot be mistaken for Pi's "P".

enforced_by: review
