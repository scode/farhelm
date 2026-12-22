---
kind: added
---

You can now build a recipe's Tensorlake snapshot from the session launcher. When a recipe has no snapshot yet, New
sandbox shows Build snapshot or Retry beside it, with the same progress and errors as Settings → Recipes.

The build bills while it runs and starts only from that button. It keeps going when the launcher closes, and it never
chooses the recipe or starts the session. Pressing Build when another build has just finished no longer pays for a
second one. Settings → Recipes now also asks for Farhelm's SSH key before it offers a build, since the build failed
without one.
