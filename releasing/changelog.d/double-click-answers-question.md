---
kind: fixed
---

Double-clicking a button no longer also answers the question that the first click opens. Before, a double-click on
Launch could confirm the warning that came up in the same place and start a billed sandbox or a YOLO session, and a
double-click on Delete session could go on to delete the whole sandbox.

The second click of a double-click now gives no answer to any question Farhelm asks, Cancel included, nor to an agent
permission request, an agent approval card, or Submit, Decline, or Cancel on an agent's question form (form navigation
such as Next, Back, and Skip still responds to rapid clicks). A separate click answers as before. The bug was found by
reading the code; nobody is known to have hit it. The Delete session case needs the sandbox to lose its connection while
the question is open. Deleting a recipe had the same bug: a double-click on Delete could also accept the second warning,
that an unfinished container image may be left behind on a host.
