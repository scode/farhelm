# Looking at the SSH form and back clears the sandbox name and recipe in Add host

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user names a sandbox, picks a recipe, clicks SSH to compare and clicks back. Name and recipe are empty and the form
loads its account settings again. The SSH fields survive the same trip, so there is no reason to expect this. With the
keyboard, one press of an arrow key on the kind choice is enough.

## Details

`choose_kind` (`crates/gui/farhelm-gui/src/hosts/add.rs:805-817`) replaces the form: choosing SSH drops the sandbox form
with its draft, and choosing the sandbox builds a new one without a seed. The SSH destination and alias live on the
dialog itself. The test `the_kind_choice_swaps_bodies_keeps_the_ssh_draft_and_starts_the_sandbox_afresh`
(`crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs:149`) pins this; its comment gives only the old dialog's
behavior as the reason.

The launcher's Agent and Command choice, drawn with the same control, keeps its draft. Verify: read `choose_kind`. Fix:
keep the sandbox form, or its seed, for the life of the dialog and read the account again on return.

Suggested bucket: `other`, because two short fields are quickly entered again.

Confidence: Confirmed from source.

Possible cover: No rule was found that asks for or accepts the reset.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
