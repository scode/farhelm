---
kind: fixed
---

When something you confirmed is refused, such as removing a host, pressing Enter again too early can no longer retry it
or pick "Remove, don't ask again" before the reason is on screen.

This covers every question that stays open with the reason after a refusal: removing a host, importing a configuration,
allowing tunnels, and, when saving the setting fails, the session launcher's agent setup question and the YOLO question
that the launcher and Replace ask. Cancel and Escape still work right away. The window was very short, about one screen
redraw.
