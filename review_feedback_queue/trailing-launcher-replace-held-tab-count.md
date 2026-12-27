# A press can survive a changed shell warning

Reviewed commit: 41a4fb37550a18c805afa457174f65b7111eacaf

## TLDR

A click begun when the warning names one shell can still trigger replacement after it changes to two. The question is
whether that press must be rejected even where closing both is allowed.

## Details

R-7KJS4 accepts closing the additional shell once any tabs were shown. The separate R-45WFZ guard still requires
rejecting a press across a live warning change. Keep that mismatch. No shown change from zero tabs is needed for this
case. See `CONTRACT/destructive-consent.md` (R-7KJS4: Tabs opened too late to be counted),
`crates/gui/farhelm-gui/src/prompt/CONTRACT.md` (R-45WFZ: Answers wait until the question is on screen).

### Evidence at the reviewed revision

R-7KJS4 accepts closing the additional shell once any tabs were shown. The separate R-45WFZ guard still requires
rejecting a press across a live warning change. Keep that mismatch. No shown change from zero tabs is needed for this
case. See `CONTRACT/destructive-consent.md` (R-7KJS4: Tabs opened too late to be counted),
`crates/gui/farhelm-gui/src/prompt/CONTRACT.md` (R-45WFZ: Answers wait until the question is on screen).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `keys-1/l18` at `crates/gui/farhelm-gui/src/prompt.rs:1496`.

Commit `41a4fb37550a18c805afa457174f65b7111eacaf` (incomplete live-warning coverage)

Under crates/gui/farhelm-gui/src, session_list/replace.rs:141-153 and session_list/delete.rs:134-147 print the number,
but launcher/view.rs:590-593,1488-1495 deliberately uses the same permission for different nonzero counts.
launcher/request.rs:862-878 carries the guard without the count. With the same running source and otherwise unchanged
connected request, launcher/view/yolo_question.rs:59-90,183-197 supplies an equal YoloAsk. prompt.rs:1491-1500 therefore
never increments wording. Even after presentation, :1063-1072 keeps the old mark so :856-874 accepts the release.
Compare one and two tabs with the pointer still on the answer. Include the displayed source warning in revision
comparisons separately from permission equality.

Suggested bucket: highest, the additional shell and its work can be ended.

Confidence: confirmed by source for unchanged layout at the pointer, no execution.

Possible cover: R-9BG71 permits an all-tabs warning to cover all tabs. R-45WFZ separately requires rejecting a press
across any live warning change, and the one-tab wording explicitly says “closes it”. R-6DWQA permits the update but does
not waive the press guard.

Proposed drop: none Source confirmation: crates/farhelm-proto/src/lib.rs:3562-3570 compares tabs.is_empty(), and
launcher/launch.rs:455-459 represents Replace by key and body alone. Neither changes when only the number of nonzero
tabs changes. This concerns the displayed wording, independently of any per-tab identity requirement.
