# The rule for a group's session count differs from the app when the list is cut

Reviewed commit: 3c543c9d8cf879efc7266a0c6cee6e260714ee6d

## TLDR

No user-visible problem was found. When there are too many sessions to list, the app shows no count beside a group's
name, and a warning above the list says that the list is cut. The written rule says that the group's count itself
carries the warning. Someone who follows the rule could put back a count that is too low.

## Details

Bucket: `other`. Only the rule's text looks wrong.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; not reproduced.

Coverage check when recorded: not covered.

- `cut-session-list-wording-differs-from-spec.md` is about the warning's words. Its plan,
  `plans/queue/rules-sessions-and-launching.md` (PR 10), edits R-39S32, R-CTQCG, R-CYJQ1 and R-XDAA9, and only honors
  R-DCSD3.
- No TODO.md or BUGS.md entry covers it.

Location: `CONTRACT/session-list.md:200` (R-DCSD3; its detail is at `:969`)

The rule: "A header count is the member count, or N of M under a filter; groups with no matches are hidden; incomplete
counts carry the partial-reply warning." The detail adds: "An incomplete count follows R-CYJQ1."

The app makes a group's count only while the list is complete (`counts.is_none_or(|c| !c.truncated)`,
`crates/gui/farhelm-gui/src/session_list/groups.rs:794`), and the header draws nothing in its place (`:317`). The
warning is a band above the whole list (`crates/gui/farhelm-gui/src/session_list.rs:1173`, `:1267`). That looks right:
rows missing from a cut list would make a group's count too low.

Fix: say in R-DCSD3 that a cut list shows no group counts, and that the warning above the list stands for all of them.
No test in `groups_tests.rs` uses a cut list, so one could be added with it. No code change.

Confidence: confirmed from source that the code and the rule's text differ. That the code is what was meant is a
judgment; no recorded decision was found.

Possible cover: R-CYJQ1 asks only for a warning "instead of claiming a complete matching count", which the app does. It
does not settle R-DCSD3's own words.
