---
kind: fixed
---

Setting an empty post-clone command for all hosts with `farhelm helm checkout-config` now says that it disables the
command for hosts without their own. Before, it said "for this host".
