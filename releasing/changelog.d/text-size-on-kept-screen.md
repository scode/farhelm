---
kind: fixed
---

Changing the terminal text size redraws a disconnected terminal's screen and history at the new size at once. Before,
their old text was drawn into cells of the new size until the terminal was connected again, which garbled it.
