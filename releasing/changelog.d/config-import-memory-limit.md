---
kind: fixed
---

Opening a maliciously crafted configuration file could use up memory and crash the app before it showed what the file
held. Farhelm now refuses such a file.

A configuration file that was unpacked and packed again with an ordinary archive tool may now be refused, because such
tools can add records that Farhelm's own exports never have. Files exported by Farhelm import as before.
