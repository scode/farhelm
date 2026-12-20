---
kind: breaking
---

`farhelm agent hosts` now reports `environment-changing` while a sandbox or container suspends or resumes, or a stopped
container starts. Scripts that check for `tensorlake-changing` need to match the new state.
