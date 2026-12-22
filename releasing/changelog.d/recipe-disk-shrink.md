---
kind: changed
---

Making a recipe's disk smaller than its built snapshot now says what that means. The editor shows both sizes before you
save. Add host, the session launcher and quick launch shortcuts say why the recipe can't be used and where to rebuild
its snapshot. Before, the recipe could still be marked ready, and a new sandbox was refused only after you tried.

Saving never rebuilds the snapshot, because a rebuild is billed. Choose Rebuild snapshot in Settings → Recipes, or make
the disk larger again. Existing sandboxes aren't affected.
