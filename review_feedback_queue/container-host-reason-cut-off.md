# The reason a container host is greyed out is cut off, and its hover help does not repeat it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user has two machines and wants the one that is greyed out in the Container host list. Its row begins to say why, but
the text is cut off at the width of the list. Hovering shows "The host where Podman will create and run this container."
The row cannot be chosen, so the full reason never appears in the launcher. The user has to guess that the Containers
page in Settings has it.

## Details

`build_placement_controls` (`crates/gui/farhelm-gui/src/launcher/destination_rows.rs:255-273`) gives every container
host option the same help and passes the reason to `unavailable`. `Select` adds it as a suffix
(`crates/gui/farhelm-gui/src/components/select.rs:740`), and `MenuItem` keeps a choice and its suffix on one truncated
line (`crates/gui/farhelm-gui/src/components/menu_item.rs:324`). The arrow keys skip an unavailable option. Reasons can
quote command output, so they are often long.

The Recipe list beside it already solves this. `recipe_choice_help`
(`crates/gui/farhelm-gui/src/environment_ui.rs:1736`) puts the whole refusal in the help because a reason "is often too
long for the list by itself". The note under Container host shows a full reason only for the chosen host.

Fix: build the container host option's help from the host's name and its whole reason, as `recipe_choice_help` does, or
have `Select` do so for every unavailable option.

Confidence: confirmed from source; how much is cut depends on the reason and the width. Suggested bucket: `other`,
because Settings has the full reason.

Possible cover: R-2D97P ("disabled with their reason") and R-CWJ7Q require the reason to be shown and do not accept a
clipped one.

This came from the whole-product user-experience review. It was read in source and not run. The behavior is unchanged on
main at `f3cacd97a`.
