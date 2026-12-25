---
kind: fixed
---

"Replace as guarded instead" no longer changes the wrapper, permission mode or recent setups the New session dialog
offers. Before, it saved the replaced session's settings as if you had picked them yourself, so a wrapper command set by
a remote host or an agent could become your default on every host.

"Replace with…" still remembers what you choose there. A wrapper an earlier version already saved this way stays until
you launch that agent with another wrapper or none.
