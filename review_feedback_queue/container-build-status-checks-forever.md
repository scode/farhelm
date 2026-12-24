# New container says 'Checking build status…' for good when no usable recipe is chosen

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

With no recipe that can run in a container, New container opens with an empty Recipe. The line under Container host says
'Checking build status…' and never changes, although there is nothing to check. The same line stays when the chosen
recipe is deleted elsewhere, or its base changes to one containers cannot run, while the launcher is open.

## Details

Bucket: `other`. Only the wording is wrong. Launch is refused with the real reason.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-launcher-env-2/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-2D97P describes what the note is for and does not accept this.

Location: `crates/gui/farhelm-gui/src/launcher/view/placement.rs:249`

Launcher::place_note (view/placement.rs, from about line 230) looks up the recipe place row by the target's recipe name
and host, and treats a missing row as 'not arrived yet' (note.checking). It returns early only for a container host that
is no longer listed. environment_choices (destination_rows.rs) enters New container with an empty recipe name when no
listed recipe is pickable, including while the recipe catalog is still loading or unreadable, and the draft keeps the
empty name until the user picks one. No row can exist for an empty name. For a deleted recipe the helm stops sending its
rows, with the same result. The doc comment on place_note, and the test no_note_once_the_container_host_is_gone, state
the principle for a missing host: the note must not say it is checking when nothing is left to check. The test
a_new_environment_without_a_recipe_is_named_without_one (sandbox_view_tests.rs:305) enters New container with an empty
recipe but does not look at this note.

How to verify: that test's setup, reading launcher-place-note after entering New container. A chosen recipe whose base
is changed to one containers cannot run has the same result: the helm leaves out its row unless that place has history,
work or resources (crates/farhelm-helm/src/hosts.rs recipe_places).

Fix: draw no note unless the catalog lists the recipe and its base can run there.

Confidence: confirmed from source, not run.

Possible cover: none found; R-2D97P (CONTRACT/launcher-flow.md) says the note tells whether the recipe is ready there or
builds on first launch.
