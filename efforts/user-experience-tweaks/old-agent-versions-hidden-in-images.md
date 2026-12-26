# "Prepared today" hides that a container image's agents may be months old

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user launches containers every day and the recipe's line says "Prepared" with today's date. A new model needs a newer
Claude Code, and it is missing in new sessions. The agents were installed when the software image was built, perhaps
months ago, and only Rebuild renews them. Nothing in Settings shows that date or the versions.

## Details

Bucket: `other`. The user can rebuild once they know.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

`software` (`crates/farhelm-helm/src/environment/podman/build.rs:214-227`) reuses the recorded image whatever its age.
Only the later 'prepared' step is renewed each day. `image_line`
(`crates/gui/farhelm-gui/src/settings/recipes/places.rs:345-349`) shows the built time only when there is no prepared
time. The versions are recorded (`claude_version` and `codex_version`, `podman/build.rs`, `software`) and not shown for
containers.

Fix: show the installed versions and the build date on the line, for example 'Claude Code 2.1.0 · Codex 0.60 · installed
3 October', and say in Rebuild's help that it also updates the agents.

Confidence: confirmed from source, and unchanged on the main branch checked while recording.

Possible cover: none. The documentation says that cached images are renewed after 24 hours, which strengthens the wrong
impression.
