---
kind: fixed
---

When Farhelm cannot prepare the folder for a new checkout, the session launcher no longer tells you to wait for it.
Launch now says that the folder isn't ready and what to do: change the name, or choose the repository again. The host's
error still shows by Folder. Before, waiting did nothing, because Farhelm does not retry a failed lookup.
