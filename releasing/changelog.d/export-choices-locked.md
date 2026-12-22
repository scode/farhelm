---
kind: fixed
---

In Settings → Export & import, the choices to include credentials and SSH host tunnels are now locked while the Save
panel is open. Before, unchecking **Include credentials (unencrypted)** there hid the "Not encrypted." warning, but
the exported file still contained your saved credentials.

This could happen on the Mac, where Settings stays usable behind the Save panel. An export always used the choices shown
when you clicked **Export configuration…**. The choices are also locked until the export ends, and during an import.
