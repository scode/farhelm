# Per-harness answers in the GUI: internals

Rules for changing the GUI's per-harness answers. The repository-wide rule on exhaustive per-harness dispatch lives in
the root INTERNALS; `docs/harness-marks.md` holds the procedure for mark geometry.

## Summary

- R-1BHCK: OMP's session row mark cannot read as Pi's "P" at sidebar size; whether it is the Greek capital omega or
  OMP's block-style pi is undecided (open question).

## Rules

### R-1BHCK: OMP's mark is not Pi's

Common ground: OMP's session row mark is chosen so it cannot read as Pi's "P" at sidebar size.

open-question: I0512.19 says "the row glyph is the Greek capital omega, chosen so it cannot read as Pi's "P" at sidebar
size". Today `crates/gui/farhelm-gui/src/marks.rs` draws OMP's official block-style pi instead (`OMP_PI`: the π path
from OMP's favicon with its background tile dropped, three axis-aligned rectangles that stay sharp at 12 pixels; source
and license in `THIRD_PARTY_NOTICES.md`, "OMP sidebar mark"), beside Pi's pixel-grid "P" with a detached dot. Which mark
should OMP's session row use?

enforced_by: review
