# Earlier draft consent covers a completely new draft during the inline YOLO retry

Reviewed commit: 1c09beda5c7eedbb01c6675a2bd1525471982762

## TLDR

After confirming loss of a draft, the user can clear it and compose another before answering the permission question.
That answer can discard the new writing without a fresh loss warning.

## Details

Review composer-6/f1 at 1c09beda5c7eedbb01c6675a2bd1525471982762

Separate pre-dispatch case from l3. crates/gui/farhelm-gui/src/session_list/replace.rs:446-450,592-603 retains only a
boolean. The inline question at crates/gui/farhelm-gui/src/session_pane/header.rs:716-755 leaves the live editor
available (crates/gui/farhelm-gui/src/direct_agent/view.rs:11068-11095). Clearing and retyping removes and reinserts the
stored draft (crates/gui/farhelm-gui/src/drafts.rs:808-815).
crates/gui/farhelm-gui/src/session_list/replace_yolo.rs:268-274,279-310,352-360 treats any later draft as covered if the
first was present. R-WCVME and R-CYFE7 bind the loss to what was confirmed. Compare a draft generation across the
question and setting write, and refuse or re-ask on new input. The new lifecycle test covers only absent to present.
Timing clarification: for a live source begin with the header's anchored confirmation or the row's anchored question
(crates/gui/farhelm-gui/src/session_list/menu.rs:718-736). That layer has closed when the helm refuses the first
request. The second question is inline (crates/gui/farhelm-gui/src/launcher/entry.rs:632-672,
crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs:799-819,
crates/gui/farhelm-gui/src/prompt/CONTRACT.md:364-371). CONTRACT/launch-agent-options.md:672-677,697-703 permits moving
away and keeping it open. The editor can be clicked, cleared to empty with no chips
(crates/gui/farhelm-gui/src/drafts.rs:451-452,808-815) and used to write a different nonblank draft before One time. No
second loss warning accompanies this answer. The same current check also runs before and after a permanent write
(crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs:726-743,962-970). The initial wording at
crates/gui/farhelm-gui/src/drafts.rs:865-866 says “any unsent draft” but grants no explicit future-writing exception in
CONTRACT/destructive-consent.md:114-130. Narrowing the report to a wholly new draft after an intervening empty state
avoids relying on the interpretation of ordinary edits. On success only the departed key can restore it, as in l3.

Suggested bucket: highest, a new unsent prompt can be lost. Confidence: confirmed source path. The warning describes the
whole session, but no rule explicitly extends consent to new work after the original draft is gone.

Possible coverage: none

### Related report from messages-13/l6

After agreeing to lose a recovery copy, the user can write a new message while a permission question waits. Answering
the permission question can discard that new work without another warning.

Review messages-13/l6 at d4c66c2ea7efafc078eec27413574674aba2314a extends a preexisting one-bit guard to recovery
copies.

Under crates/gui/farhelm-gui/src/, session_list/replace.rs:439-449 records only presence.
session_list/replace_yolo.rs:164-193,268-283,310,352-360 carries it through the nonmodal row or header question. If
true, no current loss comparison runs, even before a permanent setting write. The chat stays editable per
session_pane.rs:706-776,854-863 and direct_agent/view.rs:6241-6257. A running chat with a refused prompt beside a draft
can acquire a wholly new draft before a retry. Success removes the source (session_list/replace.rs:619-648). R-WCVME and
R-MSEN9 require warning before the additional loss. Compare a revision of the protected work at consent and before
retry. session_list/lifecycle_tests.rs:590-636 checks only absence followed by presence, missing true-to-true
replacement of the writing. Separate from l4 after final dispatch.

Suggested bucket: highest for substantial new writing. Confidence: confirmed from source only.

Possible coverage: Composer-6 f1.
