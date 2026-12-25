---
kind: fixed
---

Creating a session from a checkout that Farhelm keeps ready no longer fails when your Git is set to refuse unsigned
merges (`merge.verifySignatures`). Farhelm doesn't apply that setting when it brings the ready checkout up to date, just
as an ordinary clone doesn't.

It needs **Keep a checkout ready for faster launches** to be on and an unsigned commit pushed since the checkout was
prepared. Before, the launch failed at the clone step. (Plan `checkout-spares-never-block`.)
