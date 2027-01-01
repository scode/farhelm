# A template switching agents with the same model ID leaves the wrong editing state

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Switching agents by shortcut can leave a custom model impossible to copy or edit in place until the user reopens the
field. In reverse, typing can append to a catalog ID instead of replacing it.

## Details

Review report launcher-1/l3 on ec08e166997f2b5c67129d5f9b266234426d1828

In crates/gui/farhelm-gui/src/launcher/view/model_field.rs:398–414 the open field distinguishes catalog and custom IDs
by agent and spelling, but :690–704 resynchronizes by spelling alone. The template path in launcher/view.rs:1681–1693
calls drop_typed_model, which deliberately leaves an untouched list open (view/model_field.rs:573–577). Check
gpt-6-astra, an older Codex model allowed as a custom Claude ID (R-XB084,
crates/farhelm-helm/src/launches.rs:2184–2205). While browsing Codex with that choice, a shortcut setting Claude and the
same ID leaves the field empty instead of selecting the now custom ID under R-CE2QH. In reverse a moved caret can stay
in the text. Compare templates/dispatch_tests.rs:1956–1999 which only changes spelling. Track the agent alongside
list_model, preserving caret on catalog arrival alone.

Suggested bucket: other, uncommon editing failure. Confidence: confirmed by source, no execution.

Possible cover: none

Proposed drop: none
