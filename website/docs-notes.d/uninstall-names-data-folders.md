# Uninstall: which data folders stay

- `get-started/uninstall.md` says that the data folder is `$XDG_STATE_HOME/farhelm` when that variable is set. An app
  opened from Finder or the Dock does not see the shell's variable, so its data is in the default folder, and both can
  exist. Someone who follows the page to erase credentials can delete the wrong one (R-S2GM6,
  `CONTRACT/install-local.md`).
- `farhelm uninstall` now names each of the two that exists, before it asks and when it finishes. That page and
  `using/update-and-uninstall.md` already promise this output.
- `using/update-and-uninstall.md` counts repository checkouts among the paths the command prints. It does not name
  checkout folders.
