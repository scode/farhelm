# A second copy of a link inherits the first copy’s tunnel hover position or dismissal

Reviewed commit: dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f

## TLDR

Moving directly between identical links can retain a dismissed or misplaced preview until the next hover. No change of
destination.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

The independent check (DR34) left the timing unclear. Moving between adjacent links need not depend on a race.

Reviewer `link/l38`, log line 114, reviewed `dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f`.

Location — `crates/gui/farhelm-gui/src/direct_agent/links.rs:345-388`

Reviewed commit: dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f checked at f677bd92fbe8e8a2e05117c293808c31e9ce5f61.

TLDR: Move directly between two copies of the same loopback link and the tunnel hint can stay at the first one. If that
hint was dismissed, the second link can refuse a click without ever showing a fresh hint.

Details: Under crates/gui/farhelm-gui/src, direct_agent/links.rs:132-147,539-551,587-603 records a new hover by row,
ordinal and target. When the next pointer event lands on the other copy before another draw, :345-388 compares only the
URL and hint to decide whether the old display is current. The display has no row or ordinal (:166-181), so it retains
the old position (:408-425). A layer closed without a press is marked dismissed and counts as current indefinitely for
the matching target. :640-655,757-763 then refuses the click because the panel is closed. See R-NFHM0
direct_agent/INTERNALS.md:425-435,445-453 at tip identifying the hover by row, link and action, and R-99F5K
direct_agent/CONTRACT.md:205-217 for the remote hover. Key the web disclosure to the actual hovered occurrence, keep it
stable only while on that occurrence, and check moving directly across adjacent identical links with and without a prior
dismissal.

Bucket other.

Confidence confirmed for retained anchor when there is no intervening render with an empty hover. Dismissal case
requires the layer closed without a press (layers.rs:69-74,1761-1764) and no intervening blank hover draw. No changed
target, no consent bypass or observed execution.

possible_cover: duplicate URL retains accurate destination information if still visible. proposed_drop: false. Basis: no
exception for inheriting another occurrence's dismissal in R-NFHM0 or R-99F5K. The URL target type in
direct_agent/links.rs:67-75 is only a String. By contrast terminal/attached.rs:2937-2958 limits dismissal to the actual
grid cell. The dismissal case needs Escape to reach focus.rs:941-945 and layers.rs:1761-1764, for instance focus on a
page button instead of the empty prompt editor (components/text_input.rs:1055-1064 consumes the latter). Anchor reuse
without dismissal needs no key at all. direct_agent/view.rs:3539-3550 and links.rs:557-565 process each mouse move
without enforcing an intermediate empty-hover draw.
