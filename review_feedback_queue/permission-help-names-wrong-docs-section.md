# The permission help names a docs section by the wrong title

Reviewed commit: de3e6e37b5f536e8241459c145839a2741a4f17a

## TLDR

The help on a session's permission mark and in the launcher ends with: See "About permission modes" in the docs. The
docs have no section with that title. It is called "Permission modes".

## Details

Bucket: `other`. A user who looks for the quoted title doesn't find it word for word, but the real one is close.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source reading only;
not reproduced.

Coverage check when recorded: not covered.

- `trailing-permission-help-omits-always-allow-and-yolo-claim.md` is about other words of the same help. PR 6 of its
  plan, `plans/queue/menus-and-help-stay-clear.md`, rewrites the sentences before this one and keeps the wrong title in
  its new text.
- `launcher-permission-help-cut-before-warning.md` is about how the launcher draws the help.
- No TODO.md or BUGS.md entry covers it.

Location: `crates/gui/farhelm-gui/src/permission/words.rs:118` (`permission_help`)

The section is `## Permission modes` in `website/src/content/docs/docs/agents/index.mdx:222`. The launcher's `?` button
opens it by its address (`PERMISSION_DOCS`, `launcher/words.rs`), which is right. "About permission modes" is that
button's own accessible name (`launcher/view/choices.rs:648`), which can stay.

What the rules say: nothing about the title. R-5TBDD (`CONTRACT/session-status-row.md`) calls it "the docs section on
permission modes".

Fix: write "Permission modes" in `permission_help` and in `CAVEAT` in `session_list/row_marks_tests.rs:107`. The sample
text in `goldens/foundations.rs:590` has the old title too; changing it can change a reference picture. This is one line
beside those PR 6 of the plan rewrites, so it is cheapest to do there or right after.

Confidence: confirmed from source.

Possible cover: none found.
