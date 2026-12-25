---
kind: fixed
---

Applying a second template that gives a new checkout a different name now tries that name without a number first. Before,
it kept the number the first template's name had been given, so you could get `docs-3` while `docs` was free.
