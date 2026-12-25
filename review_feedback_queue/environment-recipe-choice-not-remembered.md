# New container and New sandbox start on the first recipe instead of the one used last

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user has two recipes and always works with the second. Each time they pick New container, the container host is the
one they used last, so the form looks as if it remembered their setup, but Recipe shows the first one in the list. If
they do not notice, they wait for the wrong image to build and get an environment with the wrong software and
credentials. With New sandbox that also costs money.

## Details

`environment_choices` (`crates/gui/farhelm-gui/src/launcher/destination_rows.rs:113-133`) takes the first recipe that
can be used, and `default_place` takes the last place used. The stored preferences hold `last_places` only
(`crates/farhelm-proto/src/ui_channel.rs:820`). Two other routes do bring the recipe back: New opened beside a session
in an environment (R-WF938), and choosing a recent setup.

Fix: remember the last recipe used with each provider alongside the last place, and fall back to the first usable recipe
when it is gone or cannot be used.

Confidence: confirmed from source. Suggested bucket: `other`, because the recipe is visible and can be changed before
launch, and the sandbox question names it.

Possible cover: R-2D97P states the default container host and says nothing about the recipe.

This came from the whole-product user-experience review. It was read in source and not run. The behavior is unchanged on
main at `f3cacd97a`.
