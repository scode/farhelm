# Manual removal on a Mac needs a restart

- The app's background service (its local supervisor) keeps running after the app quits (R-QG9WJ in
  `CONTRACT/durability-and-upgrades.md`). Moving the app to the Trash doesn't end it, and a fresh installation can then
  connect to that old version (from the code; not tried on a Mac). The manual steps in `docs/install_uninstall.md`,
  "Uninstalling", now restart the Mac first, with reopening windows turned off.
- `website/src/content/docs/docs/get-started/uninstall.md`, the paragraph "If `farhelm uninstall` cannot run at all",
  has the same steps without the restart.

# A stopped host is also protected from a downgrade

- Update now also refuses a host where nothing answers but a newer Farhelm is installed (R-V0PFN in
  `CONTRACT/hosts-provisioning.md`). `website/src/content/docs/docs/using/manage-hosts.mdx` describes the refusal only
  for a host that answers.

# Automatic updates skip a host after a failed uninstall

- Until the user starts something else there, or Farhelm restarts (R-39HEM in `CONTRACT/hosts-provisioning.md`). The
  same page says that remote hosts are updated as soon as they fall behind, without this exception. So does the
  "Update remote hosts automatically" entry in `website/src/content/docs/docs/using/settings.md`.
