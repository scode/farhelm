# With no templates or sessions yet, the quick switcher says that nothing matches

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A new user finds the Templates shortcut and presses it. The window shows "No templates match", although they typed
nothing. Nothing explains what a template is or how to create one, Enter does nothing, and the hints mention only
actions that need templates. The quick switcher does the same before the first session: with an empty field it says "No
sessions match".

## Details

The two texts are fixed (`crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:953-959` for templates and 996-999
for sessions). They do not depend on whether something was typed or on whether anything exists. The Templates window,
which has a New template button, is neither mentioned nor linked from the list. The quick switcher's own Quick launch
row does open that window when no template is marked for it.

Verify by opening both on an installation with no templates and no sessions.

A fix says "No sessions yet" and "No templates yet" when there are none at all, and offers to open Templates from the
second.

Confidence: confirmed from source for the texts. The premise that a new installation has no templates rests on a text
search of the helm that found nothing creating them. Suggested bucket: `other`; a dead end on first use with no harm.

Possible cover: R-MVFNJ (`CONTRACT/templates-quick-launch.md`) says that Enter does nothing when nothing matches. It
does not cover the text for an empty catalog.

This comes from the whole-product user-experience review.

The `tl:` search in New has the same fault with "No template matches"
(`crates/gui/farhelm-gui/src/launcher/search.rs:979`). `rows` (`crates/gui/farhelm-gui/src/templates/rows.rs:109-143`)
returns the same empty result for an empty catalog, for no match and before the first snapshot has arrived, so its
callers cannot tell them apart. Before the snapshot, both places should say that templates are loading, as New already
does for models.

R-PZ31S requires New to give the reason for an empty scoped search and names a pending template list. R-95D6P says that
there are no built-in templates, so the first visit is always empty.
