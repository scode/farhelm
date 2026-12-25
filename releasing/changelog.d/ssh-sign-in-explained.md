---
kind: fixed
---

Answering an SSH password or code question just before its two minutes end no longer leaves the host at **Sign-in
needed**. When adding, setting up, updating or uninstalling a host, or changing the address of a host with containers,
fails at SSH sign-in, the error now includes what SSH printed on standard output, and says why a login that succeeded
left no usable connection. If another sign-in to the same machine hasn't finished, the error says so, and to finish or
cancel its prompt first.

Before, SSH had only what was left of the two minutes to finish signing in. The error for a second sign-in was an
internal message about a deadline.
