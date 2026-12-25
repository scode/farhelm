# Leaving an unsaved recipe in Add host says "go back" but closes the whole dialog

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In Add host the user picks a sandbox, starts writing a new recipe and presses Escape to return to the sandbox form. A
question offers Save ('Save these changes, then go back') and Discard ('Discard these changes and go back'). Either one
closes Add host altogether, and the user has to open it and choose everything again.

## Details

`ask_leave` (`crates/gui/farhelm-gui/src/settings/recipes/editor/leaving.rs:151-198`) uses the same words for both ways
of leaving. Escape passes `Departure::Close`, which `editor_left` in
`crates/gui/farhelm-gui/src/hosts/add/tensorlake.rs:351-382` answers by closing the dialog, while the editor's own
Cancel passes `Departure::Back`.

Verify: follow `Departure::Close`. Fix: word the answers by departure, for example 'then close Add host', or let Escape
return to the form first.

Suggested bucket: `other`, because the words are in the help of two buttons and little typing is lost.

Confidence: Confirmed from source.

Possible cover: R-TTVXZ keeps the editor's leave question in Add host and does not cover its wording.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
