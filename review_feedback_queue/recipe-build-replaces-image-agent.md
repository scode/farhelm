# A recipe build silently replaces the Claude Code or Codex already in the image

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A team keeps a chosen version of an agent, or a `claude` wrapper with company options, in its image. A recipe on that
image builds without complaint, and sessions run the vendor's newest release in its place. The team chose its own image
to control what is in it, so it looks for the fault there, where everything is still right.

## Details

Bucket: `other`. It needs an image that ships an agent, and a custom command can work around it.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

`agent` (`crates/farhelm-helm/src/tensorlake/build_script.rs:185-197`) always runs the vendor's installer, looks in
`~/.local/bin` first, and then makes `/usr/local/bin/<command>` a link to the result with `ln -sfn`. It does not look
for an existing command. Container recipes run it for both agents (`environment/podman/build.rs`, `software`), and
Tensorlake recipes use the same script. A copy in another directory may be hidden, not overwritten.

The recipe editor's note (`crates/gui/farhelm-gui/src/settings/recipes/editor.rs:127-130`) says only that Farhelm builds
on top of the base.

Fix: keep an agent that the image already provides and that runs, or offer the choice in the recipe. At the least, say
in the note that both agents are installed and replace the image's own.

Confidence: confirmed from source, and unchanged on the main branch checked while recording.

Possible cover: R-SJ36M specifies the installation and does not mention an existing copy.
