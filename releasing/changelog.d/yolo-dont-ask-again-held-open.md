---
kind: fixed
---

After you answer the **Confirm YOLO launch** question with **Start, and don't ask again on this host**, the session
launcher now stays open until the host has saved that setting, even if you edit the form in the meantime. Before, an
edit followed by Escape or **Close** could close the launcher during the save, and you were never told that the host
now starts YOLO sessions without asking. Until the save finishes, **Launch** does nothing; once the launcher says the
setting was saved, it works as usual.

Context for curation: a template applied during the save still takes effect once the edit has retired the question, as
before. A **New sandbox** launch pressed during the save used to show the sandbox question right away; it now does
nothing until the save's reply, like any other launch.
