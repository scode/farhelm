# After a recipe edit, a container host still says Ready and new sessions use the old software

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user adds a package to a recipe, or switches its base image, and saves. For Tensorlake, Settings then warns that the
snapshot is out of date and should be rebuilt. For a container host nothing changes: the recipe still says Ready there,
the launcher says `Ready on <host>`, and the new container starts without the package or on the old base. The user must
know to press Rebuild on every container host.

## Details

Bucket: `other`. The wrong software in a disposable container is fixed by Rebuild and a new launch, the recipe editor
says that changes wait for the next build, and nothing is lost. High is arguable, because editing a recipe is ordinary
and nothing at launch explains the missing package.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-environment-2/l6`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-W34RE covers when edits take effect, not the missing warning. R-1Q83D's summary ('The
recipe row warns when the base or packages changed since the build') is unqualified but stands among the Tensorlake
snapshot rules, so it neither clearly promises the warning here nor accepts its absence.

Location: `crates/farhelm-helm/src/environment/build.rs:552`.

- `Podman::software` records the base and packages each image was built from (`podman/build.rs:314-321`; BuiltImage in
  `environment/recipes.rs:109`, `with its frozen inputs`). Within the helm, desktop and protocol code the reviewer
  searched, nothing reads the Podman record's packages afterwards, and its base is read only to choose the login account
  (`podman/build.rs`, `prepare_images_owned`).
- `fresh_image` (`podman/build.rs`) reuses the images on age, Farhelm version and source identity alone, so a launch
  after an edit uses the old pair. That part is intended: R-W34RE says base and package edits take effect at the next
  build.
- `place_view`'s Podman arm (`environment/build.rs:552-615`) derives ready, reason and freshness without comparing the
  image with the recipe, and `RecipePlaceDetails::Podman` (`farhelm-proto/src/environment.rs:375-378`) carries no data,
  so the desktop cannot tell either.
- The Settings line (`settings/recipes/places.rs`, `image_line`) then reads `Ready` with the preparation time, and the
  launcher's `place_note` (`launcher/view/placement.rs`) reads `Ready on <host>`. The Tensorlake line shows
  `Base changed since this snapshot was built; rebuild it to apply the change` or the packages equivalent
  (`settings/recipes.rs`, `snapshot_status`).
- When the prepared image later goes stale, the text is `Preparation runs at next launch`. That preparation reuses the
  old software image, so it does not apply the edit either. The user docs blur this: `containerized-sessions.md:58-60`
  says `Cached container images refresh automatically after 24 hours`, without saying that only Farhelm's own
  installation is refreshed.

Why it is wrong: this is a product gap, not a clear breach of R-1Q83D. Is that rule's changed-since-build warning
limited to Tensorlake? No sentence says so, but its context does, and nothing extends it to container hosts:

- Summary (`CONTRACT/environments-recipes.md:125`):
  `The recipe row warns when the base or packages changed since the build.` It is unqualified, but stands under the
  heading `Tensorlake snapshot builds`.
- Detail (same file, 632 onwards): never mentions the base or packages warning. It covers only snapshots, billing and
  disk size, and every test it lists is about snapshots or Tensorlake.
- Origin: in `spec-lore/frozen/SPEC.md:671` the sentence is in the paragraph that opens
  `For Tensorlake, every recipe supplies a built snapshot`, where `the build` is the snapshot build. It arrived with
  Tensorlake snapshots (744ea4122, #2946).
- The next sentence's `For a Tensorlake-capable base it also warns` was added by f19534e24 (#5881), whose stated reason
  is that container-only recipes no longer need a size. It narrows the disk warning; that change gives no sign of
  widening the first sentence.
- `crates/farhelm-proto/CONTRACT.md:787` (R-NKEZ1) repeats the first sentence without saying which provider.

So the user-visible harm stands on its own: Ready is shown for software that no longer matches the recipe. Whether
containers should warn is a decision for the maintainer, and the rule should then say which providers it covers.

Mitigation: the recipe editor says `Base and package changes take effect on the next build` (`environment_ui.rs`,
`recipe_edit_help`). It does not say that a launch on a ready host makes no build, or which hosts are behind. The first
launch on a host with no image does build with the new definition, so two hosts can run different software under one
recipe name, both shown as Ready.

Tests: the changed-packages warning is tested only for the snapshot line (`settings/recipe_tests.rs`,
`the_snapshot_lines_are_named_by_their_place`).

Verify: in a `place_view` test, give a PodmanRecipeState a fresh pair whose packages differ from the recipe's, and look
for any sign of it in the view. Fix: compare the image's base and packages with the recipe in the projection, send it as
a typed fact on the Podman details, and show it on the host's line and in the launcher note.

Confidence: confirmed from source, not observed in execution.

Possible cover: R-W34RE covers when edits take effect, not the missing warning. R-1Q83D's summary ('The recipe row warns
when the base or packages changed since the build') is unqualified but stands among the Tensorlake snapshot rules, so it
neither clearly promises the warning here nor accepts its absence.
