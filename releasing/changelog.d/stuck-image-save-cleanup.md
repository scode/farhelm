---
kind: fixed
---

If the connection to a container host drops while Farhelm saves a recipe's image, Farhelm no longer stops deleting that
recipe's older unused images there. Each later refresh used to leave another large image on the host's disk. The next
cleanup for that recipe on that host removes the ones already left behind.
