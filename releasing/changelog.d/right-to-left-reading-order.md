---
kind: fixed
---

A Hebrew or Arabic paragraph that takes more than one line now reads from its first line to its last. It used to show
its end on the first line and its beginning on the last. This applies to agents' replies, dialogs, notices and approval
cards.

This was not checked on a Mac, which is where the released app runs. From source, its lines were reversed in the same
way, and the fix handles both systems. The Linux app, not released yet, also drew most of such a paragraph outside its
box in places like notices and session titles; that is fixed too.
