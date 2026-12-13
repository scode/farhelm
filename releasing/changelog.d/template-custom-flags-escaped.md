---
kind: fixed
---

The template editor now shows hidden characters in the permission flags of a template's Custom approvals as visible
escapes, like its other text fields. Such flags are read-only and kept unchanged when you save other edits; removing
Approvals and adding it again replaces them.

Invisible and direction-changing characters (zero-width spaces, right-to-left overrides and the like) can make text look
different from what Farhelm stores and runs. An agent can write a template's custom flags, and the editor was the one
place that showed them as typed; the Templates list, the launcher and the session's details already spelled such
characters out. Saving new flags that hold such characters is still allowed. A custom agent's effort box is the one text
field that still does not escape: it refuses such characters at save.
