# Some dialogs and questions show a line under the title, or a failure reason, that screen readers never get

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When Farhelm's own words stand in the line under a dialog's title, or say why an answer in a question failed ("Couldn't
save the setting."), they are on screen only. Someone using a screen reader isn't told them. The warnings of Delete,
Stop and the other questions had the same problem and no longer do. The steps of a host's setup or uninstall are silent
as well, and in the bulk questions a running session's status.

## Details

Bucket: `other`. What is left is a line under a title (Settings, Templates, Announcements, Trash, and Set up host's
"Farhelm is not running there yet"), the reason a failed answer gives, when it is in Farhelm's own words, and the steps
of a setup or uninstall plan. Only the uninstall's steps say what an answer removes. That weighs more than the rest,
which triage should consider for the bucket. The uninstall's warning about sessions is read.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-components-1/f1`, `gui-prompt-operations-1/f1`. Source and contract analysis
only. The recorded item covered every line of a question; it was narrowed when the change that keeps a sandbox's Delete
warning in view gave a question's lines a label (`own_words` in `crates/gui/farhelm-gui/src/prompt.rs`).

Coverage check when recorded: R-R42A3's named gap for R-R6TZG covers approval cards and an agent's Add host request
only.

Location: `crates/gui/farhelm-gui/src/components/dialog.rs:453`

A summary, a line and a reason are `Line` values. A `Line::App` renders as a bare `SharedString`, which GPUI gives no
accessible node. Two places still draw one that way:

- The summary: `DialogFrame` puts it in a plain div (`components/dialog.rs`, `if let Some(summary) = self.summary`), for
  a centered question and for every other dialog, and `inline` in `prompt.rs` does the same. A summary that names a host
  value is a `HostSentence`, which is a labelled node, so those are read. An anchored question's summary is read too.
- The reason a failed attempt gives: `Prompt::reason` in `prompt.rs`. A reason that quotes the helm is a sentence and is
  read. One in the app's own words isn't: `launcher/view/hook_question.rs`, `save()` ("Couldn't save the setting." and
  the busy line).

The landing of the change named above found two more places by reading, neither checked with a screen reader:

- A setup or uninstall plan (`crates/gui/farhelm-gui/src/hosts/setup.rs`): the introduction, the step names and their
  explanations are drawn with `host_text::element`, which gives no accessible node.
- The bulk Stop and Delete questions (`crates/gui/farhelm-gui/src/session_list/bulk.rs`): the status of a session that
  hasn't ended, and "Unknown host", are bare strings.

Why it is wrong: R-R6TZG (`CONTRACT/keyboard-focus.md`) exposes all consent, warning and status text to assistive
technology. A failure reason is status text; whether a dialog's subtitle is can be argued.

Fix: draw both through `own_words`, or give the frame's summary the label its footer note has, and assert the node with
`test_support::spoken`. Don't change `Line::label_element`, which is for text its control already announces.

Test gap: `a_summary_that_names_a_host_value_is_drawn_and_named_escaped` checks a plain-string summary only as painted
text, and the refusal tests all pass a `HostSentence` as the reason. No reason, of either kind, is announced as it
arrives; that is separate.

Confidence: confirmed by source for the missing nodes. No screen reader was run.
