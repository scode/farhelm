# "+ Add field" can open an empty box

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The documentation recommends "Don't switch" for templates that hold only a location. A user makes one with a host, a
folder and a session name, then presses "+ Add field" to add a model. An empty bordered box opens.

Nothing says that there is nothing left to add, or that agent and command fields need "Switches launcher to" set to
Agent or Command. With one of the three fields still unused, the list is just short, again without a reason.

## Details

Confidence: confirmed from source.

`Field::offered` (`crates/gui/farhelm-gui/src/templates/fields.rs:200-229`) offers only host, destination and session
name when the template sets no launch kind. `add_area` (`templates/editor.rs:1236-1300`) draws the menu's frame around
whatever is offered, also when that is nothing.

Fix: when the template is set to Don't switch, add a line such as "To add agent or command fields, choose Agent or
Command above."

Bucket: `other`.

Coverage: `R-867CZ` specifies which fields are offered and does not mention an empty menu.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
