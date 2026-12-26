---
kind: fixed
---

In the session launcher and template editor, pasting an invisible character shows its code, such as `<U+200B>`, and
leaves the field editable, including the wrapper prefix. Undo restores the text you replaced and lets you keep undoing
earlier edits.

Windows line endings in a pasted first message become ordinary line breaks.

The post-clone command in Settings takes pasted Windows line endings as ordinary line breaks too. Before, they were
saved and could make the command fail in every new checkout.

A code that you type yourself in such a field, such as `<U+200D>`, stands for the character it names, as it already did
in the launcher's other fields. That includes one that a template's text already had, once you edit that field. A
template's own text still shows as read-only when it holds invisible characters and you have not edited it.
