# Snapshots that a recipe uses as its base

- The pages on Tensorlake sandboxes and managing hosts say that deleting a sandbox deletes all of its snapshots. A
  snapshot that a recipe on the same helm uses as its base is kept (R-ZSN74, R-PEHDG).
- The cleanup of temporary build and preparation sandboxes now keeps such a snapshot too (R-ZT96Z, R-TE2SD).
- Easy to miss: once its build sandbox is cleaned up, Farhelm no longer tracks the kept snapshot. It goes on costing
  money until the user deletes it at Tensorlake (R-0JKHE).
- Easy to miss: while a snapshot is being deleted, saving a recipe with it as the base is refused (R-NEGBF).
