---
kind: fixed
---

Fixed a removed GitHub token or API endpoint token coming back on an SSH host. This could happen if the first attempt to
remove it was interrupted and the host then lost power or crashed. New sessions there could use the token again.
