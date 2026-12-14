---
kind: fixed
---

Saving your changes while closing Settings no longer closes Settings over a leftover Tensorlake sandbox or Podman
container you were deleting. If that leftover's delete question is still unanswered, or a delete you confirmed is still
running, when the save finishes, Settings stays open so you can answer the question or see how the delete went. A plain
close, or discarding your changes at the close, still does not wait for leftover cleanup.

Settings stays on the page you were on, which may not be the leftover's list; the question or the delete's outcome is
on that list's page in Settings.
