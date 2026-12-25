---
kind: fixed
---

On an agent's request to open a link, "Another tunnel action is already in progress" now goes away once you answer or
cancel the tunnel warning it was about. Before, it stayed on the approval dialog, and if the link then could not be
opened, it hid the reason.

Context: this affects only the Mac app, the only one that offers "Tunnel and open". The same PR makes an agent's request
to remove a host explain the removal in the same words as Farhelm's own "Remove host" question: the host leaves your
list, its supervisor and sessions keep running, and you can add it again. Both texts were accurate before.
