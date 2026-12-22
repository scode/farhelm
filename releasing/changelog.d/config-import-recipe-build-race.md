---
kind: fixed
---

Importing a configuration just as a recipe build, Rebuild or snapshot preparation starts can no longer let that work go
ahead with the recipe and Tensorlake API key the import replaced. It is refused instead, and trying again uses the
imported configuration. Before, it could start a sandbox billed to the previous Tensorlake account, or record its
snapshot or image in an imported recipe of the same name.

The window was very short: the import had to finish while the build was still reading its recipe and keys. Work that is
already running blocks an import, as before. Starting a session in a new sandbox or container during that window is
refused the same way.

At a container host, a Rebuild refused because of an import now answers as a conflict (409) instead of an internal
error; the text shown is the same.
