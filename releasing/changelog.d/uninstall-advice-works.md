---
kind: fixed
---

`farhelm uninstall` names each data folder it keeps, before and after removing Farhelm, including the default one when
your shell selects another. The `lsof` command it prints when something still uses Farhelm now works when the path has
accents or other special characters.

On Linux it no longer tells you to rerun the installer, which refuses to run there. It says to uninstall a host the app
set up from that host's menu in the app, and otherwise which files to delete by hand. A Mac that the app set up as a
host gets the same advice.

Checkout folders and other custom data locations are still not named.
