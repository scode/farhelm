---
kind: fixed
---

When replacing a saved credential fails to reach a host, the message names the host by its current name. Before, a host
renamed while connected was still named by its old name, or its address, until it reconnected.

Context for curation: this covers sandbox and container hosts, which shipped with credential delivery, and SSH hosts,
which gain it in this release (`ssh-host-credentials.md`).
