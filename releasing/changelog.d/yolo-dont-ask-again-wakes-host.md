---
kind: fixed
---

If a sandbox or container host suspends (or a container host stops) while the **Confirm YOLO launch** question is up,
answering **Start, and don't ask again on this host** now saves that setting, then wakes the host and launches, as
**Start YOLO session anyway** already did. Before, it closed the question with "The launch changed" and did nothing.

Context for curation: this holds only for hosts with a verified installation identity; on others any YOLO answer still
covers only the connection that refused, so the user launches again after the wake.
