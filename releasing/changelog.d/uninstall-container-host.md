---
kind: fixed
---

Uninstall now refuses right away when containers or recipe images on that host still need it, and names what to clean up
first. Before, it removed Farhelm from the host and only then said so, which left the host listed without Farhelm.
