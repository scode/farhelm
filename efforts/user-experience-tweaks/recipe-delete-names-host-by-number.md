# A refused recipe Delete names the container host by an internal number and does not name the containers

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user deletes a recipe that has images on two machines. The answer is "container host 7: owned images are still in
use; delete their containers before deleting the recipe". No screen shows host numbers, and the message does not name
the containers. The user must check each machine by hand.

## Details

Bucket: `other`. It costs a search and does no harm.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

`clean_images` (`crates/farhelm-helm/src/environment/podman/build.rs:1053-1110`) builds the text with
`format!("container host {place}: ...")` (1091), where `place` is the host's id. The recipe editor shows it as it comes
(`crates/gui/farhelm-gui/src/settings/recipes/editor/leaving.rs`).

`retire_images_unlocked` (954) asks Podman which containers use each image, looks only at whether the answer is empty,
and drops it. The sentence at 1080 then cannot name them. The recipe's own rows already turn the same id into the host's
name (`settings/recipes/places.rs:404`).

Fix: use the host's display name, and list the containers, by session name where Farhelm knows them and otherwise by
Podman's name.

Confidence: confirmed from source, and unchanged on the main branch checked while recording.

Possible cover: R-GR406 and R-G6YCY require that the provider is named, which is not enough here. None accepts the
number.

Apply the same name lookup to every image cleanup failure in `clean_images`. Use the alias shown in Hosts when set,
without exposing the SSH address behind it. If the row is gone, say “a removed container host”.
