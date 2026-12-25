---
kind: fixed
---
Cleaning up after a Tensorlake recipe build now waits until the build sandbox has shut down before it deletes that
sandbox's snapshots. A snapshot that appeared during the shutdown could be left behind and keep costing money.

The same holds for the sandbox that prepares a snapshot for launches. A sandbox that has not shut down after 30 seconds
stays recorded, and the next build or preparation, or the recipe's Delete, tries again. A build, a preparation or
another launch of the same recipe can therefore take up to 30 seconds longer while such a cleanup runs, and one that
first has to clean up a sandbox left by an earlier run fails if that sandbox takes longer than that to shut down. The
recipe's Delete waits 15 seconds and then says that the cleanup did not finish.
