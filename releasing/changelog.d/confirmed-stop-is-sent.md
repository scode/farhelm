---
kind: fixed
---

Confirming Stop now stops the session even if a filter has hidden it from the sidebar in the meantime. If Farhelm can't
send a Stop, Suspend or Stop and suspend request, the confirmation dialog in the middle of the window stays open and says
why, including when the session is being deleted or its deletion needs another try in Hosts. Before, it closed as if the
request had gone through.
