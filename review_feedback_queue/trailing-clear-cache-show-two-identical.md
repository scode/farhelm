# Clear cache can show two identical Local (this machine) targets

Reviewed commit: 1579132bb0cf9e3004ed4e252eee601a08ea2aa7

## TLDR

A remote host can have the same visible name as the local computer. Settings gives no way to tell their Clear cache
buttons or results apart, so someone can clear the wrong host and slow its next checkout.

## Details

Review hosts-11/l2 at 1579132bb0cf9e3004ed4e252eee601a08ea2aa7

Source inspection. crates/farhelm-helm/src/store.rs:2963-2981,10734-10773 checks aliases against registry names.
crates/farhelm-helm/src/aggregate.rs:124-141 uses "this machine" for the local default, allowing a remote alias "Local
(this machine)". crates/gui/farhelm-gui/src/hosts/identity.rs:37-39,129-134 substitutes that exact label locally.
crates/gui/farhelm-gui/src/settings/checkouts.rs:280-285,350-381,412-425 uses that name alone for row, status and
button. Both connected rows have the same action and no destination. The stable ID guard at 444 dispatches the chosen
row correctly but cannot resolve the display ambiguity. Check labels for this pair and include distinct host kind or ID
when rendered names match, including accessible labels and retained outcomes.

Suggested bucket: other, rare confusion involving regenerable copies only. Confidence: confirmed by source.

Possible coverage: R-S6C8B checks registry names only. R-457RG permits one click.

Correction to synthesis citation: R-SD8RV is in CONTRACT/hosts-connection.md:339. Prefer a kind marker. The shipped Add
host form accepts spaces and parentheses and transmits the alias
(crates/gui/farhelm-gui/src/hosts/add.rs:432-445,475-481,827-829). No adoption required. No evidence of losing work from
the naming collision alone.
