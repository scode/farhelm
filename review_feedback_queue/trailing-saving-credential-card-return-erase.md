# Saving another credential after card return can erase a hidden endpoint draft

Reviewed commit: 980938f5ae61e017e233d779d4714804287c4a66

## TLDR

Enter after leaving an approval can save a changed credential choice and erase the endpoint address kept behind None.

## Details

Review hosts-18/f1 at 980938f5ae61e017e233d779d4714804287c4a66

All paths relative to crates/gui/farhelm-gui/src/. The new has_url_edits at hosts/settings/credentials.rs:453–457
recognizes the URL as writing, but Close alone uses it. Follow the hidden endpoint test with a GitHub credential choice
in that section. The changed choice enables Save (353–368,632–642), while drafted_endpoint omits the URL (574–581). Save
at 393–408 remains a normal primary button. focus.rs:3003–3025 prefers that previous button to the neutral page. Enter
sends the selection and success reloads every URL, replacing the hidden draft with the empty value (709–727,549–557).
This is the same successful-write loss as Use default at settings/checkout_field.rs:493. Mark Save as discarding when it
would omit edited text, or retain that draft. Test returning from Save before a successful reply. R-VJ0D4 requires
reload but does not require focus to return to Save. The omission predates the change and remains in the modified
section. Additional validation. hosts/settings/tests.rs:3370–3394 and 3547 supply the two choices.
settings/named_credentials.rs:54–62 supplies an empty URL for None. components/button.rs:193–201,1568–1577 and
focus.rs:806–807 confirm that Primary without discards qualifies for return.

Suggested bucket: other, uncommon loss of easily retyped form input. Confidence: confirmed by source only.

Possible coverage: none
