---
kind: fixed
---

In **Templates**, a click on a field's control (its **✕**, a choice such as **Switches launcher to**, or an
**+ Add field** item) that lands just as another template opens no longer edits the template that just opened. Before,
such a click could change that template's unsaved draft, an edit made in a template the user had not touched.

Context for curation: this needs a click on the list and one on the old editor in quick succession, before the window
redraws; the editor did then show "Unsaved changes" and leaving asked first. Save, Duplicate and Delete were already
guarded the same way.
