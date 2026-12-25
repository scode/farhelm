---
kind: fixed
---

A first message in the session launcher, or a field in the template editor, stays editable when you paste text with
Windows line endings or invisible characters into it, such as the one inside many combined emoji. Windows line endings
become ordinary line breaks, and each invisible character shows as a code such as `<U+200D>` as soon as you paste it.

The post-clone command in Settings takes pasted Windows line endings as ordinary line breaks too. Before, they were
saved and could make the command fail in every new checkout.

A code that you type yourself in such a field, such as `<U+200D>`, stands for the character it names, as it already did
in the launcher's other fields. That includes one that a template's text already had, once you edit that field. A
template's own text still shows as read-only when it holds invisible characters and you have not edited it.
