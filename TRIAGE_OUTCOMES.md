# Triage outcomes

## trailing-shared-replace-notice-changes-target.md

- Outcome: `fix spec+code`
- Assessment: Two Replace with launches fail one after the other. The second takes over the notice as the user clicks
  Open launcher, and its form opens. Mostly fixed by #6868, which names titled sessions in the notice and form. What
  remains: the button and Dismiss act on the newest failed launch, not the one shown, and for an untitled session the
  form says only "delete the current one", which may not be the session on screen. Checked on main (`18aa078e2`) by
  reading the code (`launcher/launch.rs`, `launcher/view/search.rs`), not reproduced. Bucket: `high` for the untitled
  case, otherwise `other`.
- Decision: One question settled 9 findings: "Which remaining stray clicks and key presses should Farhelm ignore?" The
  maintainer chose "Fix items 1-5, drop 6-9" on 2026-12-28. For this finding that means `fix spec+code`. The item's text
  named both parts below. Rules to change: R-9JKB8, and R-G2CDR if its text needs it.
- Completion criteria: The form identifies an untitled session by folder and host. Open launcher and Dismiss act on the
  failed launch the notice showed when the press began. Tests cover both.
- Execution: planned in `plans/queue/keep-replace-warnings-visible.md`
