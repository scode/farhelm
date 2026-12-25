# Uninstall leaves the Grok and Antigravity hooks

- Both `farhelm uninstall` and the uninstall of a host now name the hook files Farhelm set up for Grok and Antigravity
  and say how to delete them (R-S2GM6, `CONTRACT/install-local.md`; R-D9RM5, `CONTRACT/hosts-provisioning.md`). They
  are not deleted. A Grok hook file under a custom `GROK_HOME` can go unmentioned.
- The pages that list what stays (`get-started/uninstall.md`, `using/update-and-uninstall.md`, `manage-hosts.mdx`) say
  that agents and their settings are kept, but not that Farhelm changed those settings.
