---
kind: fixed
---

When you replace a failed Antigravity (ACP) session through **Replace with** and Farhelm asks a question first, such as
whether to start in YOLO mode, your answer now only stops the failed agent you were asked about. Before, if the session
was restarted elsewhere and failed again while the question was open, your answer could stop the newer agent without
saying so.

Context for curation: this needs the same session to be restarted from another window or the command line while the
question waits, so it is rare. The other question it covers is the one about setting up Restart. Farhelm refuses the
answer and the launcher comes back, so you can look at the session and press Launch again. Until Launch is pressed, the
launcher still follows the session's latest state without a visible change. The plan this came from
(`replace-with-failed-run-pin`) recorded "No release note needed" as its release note, so this probably belongs only in
the folded full list.
