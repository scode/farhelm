# Closing Send feedback throws away a typed message without asking

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Someone writes a few paragraphs of feedback and then presses Escape out of habit, or closes the dialog to look up an
error text or a session name, because the dialog blocks the rest of the window. The message is gone at once. Nothing
asks first, and opening Send feedback again shows an empty message. The same happens after a failed send, right after
the dialog said "Your text is still here, so you can try again or copy it": a user who closes it to try again once the
network is back has to write everything again. Many will not.

## Details

`crates/gui/farhelm-gui/src/feedback.rs:155-161` is the dismissal hook that Escape, Cancel and the header Close all go
through. It answers `Dismissal::Close` whenever `may_close` (216-218) says that no send is out, and never looks at the
message. `FeedbackDialog::new` (332) creates an empty message each time the dialog opens; only the remembered contact is
filled in. The module docs call the fields "Plain fields, not drafts" (line 12) without a reason why losing them is
fine. The sentence shown after a failure is `KEPT` (line 86).

The hover help on Cancel and Close says "Close without sending", which does not say that the text is lost. Elsewhere the
app asks: Settings (R-NS0X3 in `CONTRACT/settings-and-preferences.md`) and the Templates editor (R-W310D in
`CONTRACT/templates.md`).

To verify, read the hook and `new`. `crates/gui/farhelm-gui/src/feedback/tests.rs`,
`nothing_closes_the_dialog_or_sends_again_while_a_send_is_out`, presses Escape after a failed send with typed text and
expects the dialog to close.

A fix would keep the unsent message in memory and restore it the next time the dialog opens, until it is sent. That
needs no question and also lets the user go and look something up. Asking before discarding a message that is not blank
is the alternative. The module docs also say that a lost connection to the helm closes the dialog, so a kept draft would
cover that case, while a question would not.

Confidence: confirmed from source. Suggested bucket: `other`. The text can take minutes to write, but it is unsaved form
input, the dialog is used rarely, and the user's own key closes it. Possible cover: R-MQZ1J
(`CONTRACT/feedback-announcements-help.md`) keeps the text after a failed send and says nothing about closing.

This came from the whole-product user-experience review. It was read from source and not reproduced.

R-DBKX9 (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`) says that an editor that would leave an unsaved draft asks
first, which this dialog does not do. R-KD04V covers only connection resets.
