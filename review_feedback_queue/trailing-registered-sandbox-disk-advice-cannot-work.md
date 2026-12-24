# Setup tells users to enlarge a recipe's disk when that cannot help the host

Reviewed commit: b0f6112436cd59e7108ffe899fa2f1cc6779ddaf

## TLDR

If a recipe's snapshot is larger than the disk a Tensorlake host was registered with, setup fails and says to increase
the recipe's disk size or rebuild its snapshot, then run setup again. That host's size is fixed, so increasing the
recipe's disk changes nothing and setup fails again with the same words. The user has to rebuild the snapshot at the
host's size, or remove the host and add it again, and nothing says so.

## Details

Bucket: `other`. Misleading recovery advice. The host stays listed and nothing is lost.

From the trailing review of `ee83080ac531a020e31579c8274936a4ec8ba21a..b0f6112436cd59e7108ffe899fa2f1cc6779ddaf` (run
`e8b5f226-58d4-447b-8d4a-899122f1c799`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Source and contract analysis only.

### `ensure_snapshot` gives the new-host remedy for a registered host

Reviewer record `recipe-delete-and-disk/f1` (finding, log line 3); locations:
`crates/farhelm-helm/src/tensorlake/build.rs:568-571` and `:614-617`.

- Introduced by: the wording is from `ca28b604b876770b1ab757783416f83ad1709313` (#2973).
  `fb9a4652eeea567765d4b6f54799a0da00df17af` (#5921) reworked the neighboring refusals and left this one.
- Confidence: confirmed by source; not observed in a running app
- Proposed drop: none
- Possible cover: R-1Q83D (`CONTRACT/environments-recipes.md`) accepts that setup of a registered host joins a running
  rebuild and checks its result. It does not accept the wrong remedy.

Both refusals say "the recipe's snapshot needs a larger disk; increase the recipe's disk size or rebuild its snapshot",
and setup appends "; run setup again to continue". The comparison uses the frozen plan's size. For a host that is
already registered, `probe_tensorlake` (`provisioning/tensorlake_add.rs:888-891`) replaces the recipe's size with the
size recorded at registration, and its comment says an existing host keeps the size it was allocated. #5921's own
comment says that "enlarging the recipe would not help it".

Two routes by source:

- Continue is pressed while the recipe has a 20 GB disk and snapshot. The recipe is then enlarged to 30 GB and rebuilt.
  Create still sees the old snapshot, which fits, and registers a 20 GB host. Setup joins the rebuild and refuses its 30
  GB result.
- Setup of a host fails for any reason before its sandbox exists. The recipe is later enlarged and rebuilt. Running
  setup again compares the new snapshot with the host's recorded size. (Added by the commissioner from the same lines;
  no race is needed.)

The tests `a_joined_build_too_large_for_the_new_disk_is_refused` and
`a_rebuild_on_a_smaller_disk_is_joined_and_then_used` assert only "larger disk", so they would not notice the wrong
remedy.

Fix: for a registered host, name its fixed disk size and the remedies that work: rebuild the snapshot at that size or
smaller, or remove the host and add it again.

Extended from the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-tensorlake-5/f8`.

### More on the rerun route, from the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631`

At that commit the messages are at `crates/farhelm-helm/src/tensorlake/build.rs:576-579` and `:622-625`. The second
route above is confirmed there from source, for example after Tensorlake definitely refuses the create (a quota, say),
so that the row has no sandbox ID and no outstanding create.

- The setup probe still makes an offer. It skips the disk fit check for a host that already exists, and its comment says
  that "enlarging the recipe would not help it" (`crates/farhelm-helm/src/provisioning/tensorlake_add.rs:922-927`), so
  the user confirms a setup that is bound to fail.
- A later check has another remedy that cannot be followed: "the prepared snapshot needs at least {} GB disk; choose a
  larger host" (`tensorlake_add.rs:1637-1641`). No control changes an existing host's size.
- Fix: for a rerun, refuse at the probe already, with the remedies named above, and correct the prepared snapshot's
  message too. To verify, rerun setup for an unrecorded row whose resources are below the stored snapshot's `disk_gb`.
