# A field added to a template does not get the keyboard

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user opens "+ Add field", picks Initial prompt, and starts typing. The field appears further up, among the others, but
the keyboard stays near where the menu was. The letters go nowhere. A space or Enter in the text can press the button
that has focus.

The user has to find the new field and click into it, or walk back with Shift+Tab. This happens each time a field is
added, which is the main step in building a template.

## Details

Confidence: that the code places no focus is confirmed from source. Which control ends up with it is not verified.

`add` (`crates/gui/farhelm-gui/src/templates/editor.rs:535-540`) sets the value and closes the menu, and moves no focus.
When the menu item disappears, the general recovery picks the nearest control that can take focus
(`crates/gui/farhelm-gui/src/focus.rs:1448-1471`). Near the menu are the new field's own controls, "+ Add field" and the
footer's buttons, so the result depends on the layout.

The editor does place focus in a similar step: Replace name moves it into the name box (`editor.rs:623-631`).

To verify: add Initial prompt by keyboard and read which control is focused.

Fix: focus the added field's first control, which also scrolls it into view.

Bucket: `other`. A small annoyance, repeated often.

Coverage: the detail of `R-KR9GC` says only that focus stays inside a dialog. It does not accept this.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
