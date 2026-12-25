---
kind: fixed
---

Creating a session from a checkout that Farhelm keeps ready no longer fails when the repository has moved an existing
tag, such as a "nightly" tag, since the checkout was prepared. The new checkout has the tag where the repository has it
now, as an ordinary clone does.

It needs **Keep a checkout ready for faster launches** to be on. Before, the launch failed at the clone step. (Plan
`checkout-spares-never-block`.)
