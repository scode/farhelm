# The highlighted Show all switch can turn into a model pick when the catalog arrives

Reviewed commit: 6332794c6ee38d27ce286970b8961bb945124be5

## TLDR

When the model list arrives, pressing Enter on Show all can select a model and close the list.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `badge/badge13`, log line 47, reviewed `6332794c6ee38d27ce286970b8961bb945124be5`.

Location — `crates/gui/farhelm-gui/src/launcher/view/model_field.rs:152-189,357-360`

TLDR: In the Model field, trying to reveal other agents’ models while the catalog is loading can instead select a model
and close the list. This changes the draft, without launching.

At tip under crates/gui/farhelm-gui/src/launcher, view.rs:191,506-517 starts an asynchronous catalog read and installs
its result without updating the model field highlight. view/model_field.rs:89-99,127-132,152-164 and model.rs:104-128
allow an empty filter with a selected agent in New. Up selects ShowAll at slot 1 while the catalog is empty
(view/field_list.rs:52-67,106-110). When matches arrive, ShowAll moves to the end.
view/model_field.rs:104-118,357-360,384-398,417-427 paints the old slot as selected, now a model. Enter even before
repaint reads fresh rows at the same numeric slot (view.rs:839, view/model_field.rs:169-189 and model.rs:181-186).
Instead of toggling ShowAll at :215-218, :226-240 applies the model and closes the list. With ShowAll already enabled,
this can also change the agent.

R-95K17 launcher/INTERNALS.md:87-88,394-397 calls for the arrow-highlighted row. view_tests.rs:3093-3129 shows Up can
highlight ShowAll before the reply but presses Enter before answering.

Check with the reply between navigation and Enter, retaining ModelOption identity through the answer. Existing model
selection code in a changed list, no attribution to the badge drawing. Source confirmed, no runtime observation.
Possible overlap with R-WRWWN CONTRACT/launcher-composer.md:389-392 on early search results, but the explicit highlight
also moves on redraw. No proposed drop. Confirmed pre-existing in c077ca07355ee7dc386d6da49e49b9c09bb02aa8
launcher/view/model_field.rs:88-105,151-188. Reviewed revision uses the same cited paths and lines except that the
pending test is view_tests.rs:3023-3059.

R-P2EH0 CONTRACT/helm-connection.md:350-353 calls the item the user highlighted “their explicit choice”.

R-5NHH8 :321-325, R-NX2GG :343-348 and R-WRWWN CONTRACT/launcher-composer.md:389-394 could cover acting early or a
trivially reversible stale control. None explains transferring the explicit highlight after redraw when ShowAll still
exists.

R-98DHP CONTRACT/launch-agent-options.md:326-333 conditions switching agents on choosing the other agent's model. This
is a selection correctness issue even without early input, no separate destructive consequence.

**possible cover** — Base c077ca07355ee7dc386d6da49e49b9c09bb02aa8. R-WRWWN, R-5NHH8, R-NX2GG for pre-frame input only.
Distinct from slash l4 and l5.

**proposed drop** — false

**bucket** — other

**confidence** — confirmed

**potentially highest** — false

**basis** — Explicit keyboard target changes when matches are inserted. The only established consequence is a different
draft selection. R-95K17.
