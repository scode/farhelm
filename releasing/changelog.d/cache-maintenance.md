---
kind: fixed
---

Farhelm now tidies the shared repository cache even when it can't prepare a checkout for the next launch. Repeated
failures could leave the cache taking up more disk space than necessary.
