---
kind: fixed
---

Importing a configuration can no longer let work that began just before it go ahead with the recipe, custom agent or
Tensorlake API key the import replaced. Building or rebuilding a recipe, preparing its snapshot, deleting a recipe,
starting a session in a new sandbox or container, and answering an Add sandbox question that was already open are now
refused in that case, and trying again uses the imported configuration. Before, such work could start a sandbox billed
to the previous Tensorlake account, record its snapshot or image in an imported recipe of the same name, delete that
recipe, or run the replaced custom agent's command.

For most of these the window was very short: the import had to finish while the work was still reading its recipe, keys
or custom agent. An Add sandbox question was exposed for as long as it stayed open, which can be minutes, but the app
normally allows no import while one is open. Work that is already running blocks an import, as before.

The refusal now reads "This overlapped with a configuration import. Try again once the import has finished." everywhere.
At a container host, a Rebuild refused because of an import now answers as a conflict (409) instead of an internal
error.
