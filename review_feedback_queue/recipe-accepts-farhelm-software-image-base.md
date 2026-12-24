# A recipe can use another recipe's Farhelm-built image as its base, and Farhelm later deletes that image

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm says images it manages cannot be used as a recipe's base image, but it only refuses one of the kinds it makes.
If the user picks one of the others, Farhelm accepts it and may delete it later when the recipe that produced it is
rebuilt or deleted; rebuilding the recipe that depends on it then fails.

## Details

Bucket: `other`. The user has to name a Farhelm-built image as a base, and what is lost can be rebuilt from its source
recipe.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-environment-2/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-APDPJ refuses 'a checkpoint image Farhelm manages' as a base without defining the term,
so it may mean only the prepared kind. R-9ANMT governs Tensorlake snapshots only.

Location: `crates/farhelm-helm/src/environment/podman/build.rs:1128`.

Farhelm commits three kinds of image, labelled farhelm.artifact = managed-base, software and prepared
(`podman/build.rs:130`, 315, 528; the label is set at `podman.rs:732`). `pull_base` refuses only `prepared`
(`build.rs:1126-1130`), so a `localhost/farhelm-<tag>-software:<id>` reference or the image's ID passes. The producing
recipe keeps ownership: a successful Rebuild puts its old software image in `retired_images` (555-557) and recipe Delete
does the same (1075). Retirement checks only the helm and recipe labels and that no container uses the image (969-1023);
a second recipe naming it as a base is not looked at. The dependent recipe's next Rebuild then finds the reference
missing and tries to pull it.

Spec: R-APDPJ says `a checkpoint image Farhelm manages is refused as a recipe base` without defining checkpoint image.
The module header calls both kinds checkpoints (`build.rs:1`). The Tensorlake counterpart is explicit: R-9ANMT refuses
`any recorded snapshot Farhelm built for a recipe (its own included)`, `any recipe's current or retired snapshot`, with
the reason that `Farhelm deletes those snapshots when their recipe moves on`. The same reason holds for the software
image here.

Test gap: `projected_image_inspection_keeps_the_checkpoint_base_refusal` (`podman/tests.rs:945-953`) plants only the
prepared label.

Verify: call `pull_base` with an inspected artifact label of `software`; it returns Ok. Fix: refuse any image carrying a
farhelm.artifact label, or at least one with this helm's farhelm.helm label, and define checkpoint image in R-APDPJ. An
image the user commits from a Farhelm container inherits these labels, so the refusal by label alone would also catch
those.

Confidence: confirmed for the accepted base and the retirement; likely for the contract violation, because the refusal's
own text says `installation checkpoint`, which may mean the prepared kind only.

Possible cover: R-APDPJ refuses 'a checkpoint image Farhelm manages' as a base without defining the term, so it may mean
only the prepared kind. R-9ANMT governs Tensorlake snapshots only.
