---
kind: fixed
---

For a new container, the session launcher no longer says "Checking build status…" for good when there is nothing to wait
for. It now says that the recipe isn't available on the chosen host, or why the build status couldn't be loaded. With no
recipe chosen it says nothing about a build.
