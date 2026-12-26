---
kind: fixed
---

Stacking launch templates now keeps the YOLO warning for a command that stays in place. When a template adds a command without a YOLO answer, Farhelm asks again if the earlier answer was “not YOLO”.

Agents creating a template with a resume command now have to say whether it bypasses safety checks. A command-line launch with a missing answer needs `--yolo` or `--no-yolo`.
