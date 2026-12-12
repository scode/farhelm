# Model keyboard navigation does not expose the highlighted row as the input’s active descendant

Reviewed commit: 6332794c6ee38d27ce286970b8961bb945124be5

## TLDR

Screen readers can miss which model the arrow keys highlighted.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `badge/badge17`, log line 55, reviewed `6332794c6ee38d27ce286970b8961bb945124be5`.

Location — `crates/gui/farhelm-gui/src/launcher/view/model_field.rs:355-360,394-432`

TLDR: Keyboard users of the Model field can move the selection, but the highlighted model and its new Experimental
warning do not receive the accessibility focus promised by the launcher rule. This is a source-level accessibility
contract discrepancy, no claim about what a particular screen reader announces.
crates/gui/farhelm-gui/src/launcher/INTERNALS.md:89-90 R-JE7NV says “Arrow and Enter reach them through the input's
active descendant”.

Detail :399-404 explains keeping the input focused because blur closes the list.
view/model_field.rs:152-164,307-321,355-360,394-432 tracks the index and hands OptionRow the label and selected flag. No
GUI call to aria_active_descendant. vendor/gpui-pre/src/elements/div.rs:1408-1421,2432-2436 and
window/a11y.rs:379-385,564-570 require the descendant's explicit marker and a focused ancestor. Therefore a new
accessible name on an option alone does not provide this relationship. Preserve keyboard focus, arrange an accessibility
relationship that reaches the popover and check the accessibility tree after Arrow. Pre-existing navigation exposed by
the changed rows. No loss of the accessible name itself under R-X7A0R. Possible cover: rule may be phrased in terms of
the previous implementation. No explicit exception or proposed drop. Verified the implementation link.
Cargo.toml:262,288-294 uses the vendored GPUI. crates/gui/farhelm-gui/src/components/option_row.rs:183-185 sets
aria_selected. launcher/view/field_list.rs:128-149,218-252 draws the list as a separate non-focusing popover.
vendor/gpui-pre/src/window/a11y.rs:258-271,564-584 requires a focused ancestor and otherwise reports the ordinary focus.
Adding only a child flag in that popover would not remedy the missing ancestor. The original base
c077ca07355ee7dc386d6da49e49b9c09bb02aa8 launcher/view/model_field.rs:401-419 already used only .selected(active ==
Some(index)). spec-lore/ledger/old-index.jsonl:1230 maps the existing active-descendant obligation to R-JE7NV. The issue
is confined to the active relationship. Arrow and Enter still work, and Tab need not enter the list.

**possible cover** — Pre-existing model keyboard behavior. R-JE7NV may describe legacy intent.

**proposed drop** — false

**bucket** — other

**confidence** — confirmed

**potentially highest** — false

**basis** — R-JE7NV names an active descendant, separate from the list option selected state. No screen reader testing.
