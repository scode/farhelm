# Saving from below a filled invalid tunnel scrolls its captions and row number out of view

Reviewed commit: f2a010120c22efe71f3290db85f5e2f4c8cbdc7c

## TLDR

If an earlier filled tunnel has an invalid value and you save from farther down the list, Farhelm shows its inputs but
cuts off the field labels and tunnel number. The next row's number is the first one visible.

## Details

Review misc-7/l5 at f2a010120c22efe71f3290db85f5e2f4c8cbdc7c

Static source analysis. Under crates/gui/farhelm-gui/src/, components/tunnel.rs:283-301 puts each caption exactly 3 px
above its input, with the row number higher still (:322-329). The recipe Save at settings/recipes/editor.rs:600-610 and
host Save at hosts/settings/tunnels.rs:286-300 both target only the input. components/text_input.rs:2358-2368 records
the input wrapper alone. focus.rs:2060-2071,2129-2157 reveals an above-viewport field by placing its top 3 px inside the
viewport. This places the entire caption at or above the clip edge. A long list with a filled first row using reserved
port 22 and valid later rows supplies this geometry when saving from the bottom via the pinned footer. Confirm by
checking the first field and its caption bounds together in that direction. The added tests in
hosts/settings/tests.rs:4877-4894 and settings/recipe_editor_tests.rs:982-994 start with the bad field below the
viewport. Make the validation reveal include the labeled field block when it fits, retaining nearest scrolling for
ordinary controls.

Suggested bucket: other, the pinned message still identifies the field. Confidence: confirmed from source geometry, no
runtime observation.

Possible coverage: R-Q5RRJ and R-35CEX require persistent visible labels on filled rows. R-4XB1H explains nearest
scrolling. R-WXCAY accepts hidden help below a tabbed control, not captions above a field on Save.
