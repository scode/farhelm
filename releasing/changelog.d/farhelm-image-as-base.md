---
kind: fixed
---

A container recipe no longer accepts an image Farhelm built as its base. Farhelm could remove such an image later, and
the recipe's next build then failed. An image you built on top of one of Farhelm's images is refused as well, because it
carries the same label.

A recipe that already uses such a base goes on using the images built from it, and its next Rebuild is refused.
