---
kind: fixed
---

The template editor no longer saves a template that could never launch. A GitHub repository that isn't written as
`owner/repo`, such as a pasted web address, and a model for Grok Build, which has no model choice, are now refused when
you save. Before, the template saved without a word and every launch from it was refused.

Templates that already hold one of these still open and can be corrected or deleted. A Grok Build template whose model
is set to "Default" did launch before; the editor now asks to remove that field at the next save.
