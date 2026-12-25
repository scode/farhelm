# A startup alert tells ordinary users to set FARHELM_DESKTOP_FARHELM

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When a part of the Farhelm app is missing, for example after a partial cleanup, two alerts give advice that an ordinary
user can't follow. They name a developer setting, which has no effect on an app opened from the Dock, and they say to
reinstall or run the install script without showing how. Other alerts in the same place do show the command.

## Details

The texts are at `crates/farhelm-desktop/src/bundle.rs:393-404` and `:462-466`. The neighboring refusals at `:114-123`
print the install command (`:129`).

The words `needs its own version of the farhelm binary at` have to stay, because another part of Farhelm looks for them
(R-HYEXX). So does the sentence saying to open Farhelm again (R-GAM94). The rest can change. The test
`a_missing_sibling_names_the_path_and_both_ways_out` pins the present wording.

Fix: replace the variable with the install command in both texts.

Confidence: confirmed from source.

Suggested bucket: `other`. Rare, and the user can still find the install page.

Possible cover: R-GAM94 requires one sentence and R-HYEXX a marker in this text. Neither requires the variable.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
