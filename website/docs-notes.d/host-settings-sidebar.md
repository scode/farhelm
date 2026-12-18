# Host settings is a split dialog with a section sidebar

- Host settings now shows one section at a time from a left sidebar (Connection, Appearance, Checkouts, Permissions,
  Credentials), and the checkout folder and credentials save with Discard and Save pinned in the dialog's footer. The
  credentials button is now plain **Save** (it was **Save credentials**), and a save's result shows above the footer.
- `website/src/content/docs/docs/using/manage-hosts.mdx` still says "Click **Save credentials**" and its Host settings
  screenshot shows the old single-column dialog. `start-a-session.mdx` shows the old Permissions section in its
  `host-yolo-setting` screenshot.
- Specs: R-FDMZZ and R-48RSY in `CONTRACT/hosts-connection.md`, R-WTKZZ in `CONTRACT/environments-credentials.md`,
  R-VJ0D4 in `crates/gui/farhelm-gui/src/hosts/INTERNALS.md`. Code: `crates/gui/farhelm-gui/src/hosts/settings.rs`.
