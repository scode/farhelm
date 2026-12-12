# Experimental template rows size text dynamically even in long lists

Reviewed commit: 6332794c6ee38d27ce286970b8961bb945124be5

## TLDR

Large template lists measure each experimental label despite the fixed layout rule. The cost is unmeasured.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `badge/badge8`, log line 39, reviewed `6332794c6ee38d27ce286970b8961bb945124be5`.

Location — `crates/gui/farhelm-gui/src/launcher/view/search/start.rs:711-735,775-789`

TLDR: Opening or filtering a large set of experimental templates risks extra layout work on every result.

Details under crates/gui/farhelm-gui/src: templates/rows.rs:118-141 returns all matching templates,
launcher/view/search/start.rs:75-84,273-275 includes the entire list and launcher/search.rs:696-703 and
launcher/view/search.rs:1062-1069 do the same for tl: results. New badge-and-text pairs use unconstrained text width
(launcher/view/search.rs:1233-1239 and launcher/view/search/start.rs:711-719). Both
launcher/view/search/start.rs:731-735 and :775-789 pass None to components/command_surface.rs:97-106, selecting
text.flex_1().

R-MH2DV in components/CONTRACT.md:366-370 says “A long list supplies a computed text width” to avoid shaping every label
during probes, R-44AXK in crates/gui/farhelm-gui/INTERNALS.md:309-313 requires a computed width and flex_none(). Pass
the space remaining after the mark, warning, keycaps and gaps, or constrain the list to the short case.

Check layout probes on a large catalog in an optimized build. Existing outer flex predates the change, the added
variable-width pairs extend it.

Bucket other for a confirmed layout-contract violation, actual performance impact unmeasured.

possible_cover components/command_surface.rs:94-95 calls launcher lists short but the source has no such bound.
proposed_drop false, basis the short-list allowance does not cover arbitrary catalogs. Synthesis confirms an enforceable
implementation rule at tip, not a measured performance regression.

R-MH2DV :366-372 and R-44AXK :309-315 expressly say “enforced_by: review”. The store at tip
crates/farhelm-helm/src/store.rs:6286-6294 selects all launch_templates ordered by name. The two new badge layouts in
the existing flexible text columns still omit sizing on both entry paths. Pre-existing flexible columns limit
attribution to the new badge content. No claim that the change alone made the UI slower.

R-7Y3X4 (CONTRACT/launcher-composer.md:55-56,245-251) requires “up to three recent setups and all templates”. The
earlier suggestion to constrain the list cannot mean dropping any templates. Supply calculated widths while retaining
all rows.

**bucket** — other

**confidence** — confirmed

**possible cover** — components/command_surface.rs:94-95 calls launcher lists short

**proposed drop** — false

**basis** — R-7Y3X4 guarantees the full template list. R-MH2DV and R-44AXK are enforceable by review.
