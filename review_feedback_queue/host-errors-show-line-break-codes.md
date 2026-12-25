# Build and Podman errors show the code <U+000A> where each line ends

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user adds a misspelled package to a recipe and builds it. The reason for the failure appears on the recipe's row as
one paragraph: "Reading package lists...<U+000A>Building dependency tree...<U+000A>E: Unable to locate package
ripgrepp". The line that matters is buried, and most people do not know what the code means. A screen reader reads it
out as well. The same happens to the leftover container list in Settings, Containers when Podman prints more than one
line.

## Details

Bucket: `high`. Failed builds are common while a recipe is being written, and this damages the only explanation the user
gets, for containers and for Tensorlake snapshots alike.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

The helm keeps line breaks on purpose. `shown` (`crates/farhelm-helm/src/tensorlake/shell.rs:190-213`) says 'Newlines
are kept because an apt error reads as lines; the UI shows them as such', and `shown_failure`
(`crates/farhelm-helm/src/environment/podman_probe.rs:1662`) keeps them up to about 2,250 characters. A failed package
step sends the tail of apt's log (`tensorlake/build_script.rs`, `prelude` and `packages`).

The app wraps the whole message in `HostText`, which spells out every control character, line breaks included
(`crates/farhelm-proto/src/text.rs`, `escaped`; its tests pin 'a\nb' becoming 'a<U+000A>b'). The places found are:

- `image_line` in `crates/gui/farhelm-gui/src/settings/recipes/places.rs:333`, for a container host's failed build;
- the failed-build and failed-preparation lines in `settings/recipes.rs` (`snapshot_status`) and
  `settings/recipes/prepared.rs:105`, for Tensorlake;
- `failure_line` in `settings/containers.rs:509`, for a failed listing or Delete of leftovers. The list's error comes
  from `command_failure` (`podman_probe.rs:1716`).

The Podman check's own reason avoids the problem because the helm replaces its line breaks with spaces first
(`podman_probe.rs`, `run`). The launcher's note under Container host shows the same build reason
(`launcher/view/placement.rs:280`).

Fix: draw a multi-line failure as separate lines, each escaped on its own, as the sign-in form and the approval card
already do with their text. That still satisfies R-07RYQ, which wants invisible characters to be visible. One shared
helper would cover all the places above.

Confidence: confirmed from source on both sides, and unchanged on the main branch checked while recording. The apt lines
are illustrative. How often Podman prints several lines on a failure was not measured.

Possible cover: R-07RYQ requires escaping and does not discuss several lines of output. R-1927H asks for the failed step
and its reason on the row. `pasted-line-endings-lock-prompt.md` concerns an editable prompt.

A failed Tensorlake snapshot build and the steps on a host's setup card take the same path. Tests and reference pictures
use messages of one line, so none of them shows the fault. `sign_in_form.rs:224-232` already draws host text on its own
lines and is the model to follow. R-7KPFS is the rule to compare.
