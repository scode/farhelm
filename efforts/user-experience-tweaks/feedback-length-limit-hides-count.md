# Send feedback says a message is too long but not by how much

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The dialog attaches no logs, so a user reporting a problem pastes some. If the message passes 4000 characters, Send
turns grey and a line says "The message is longer than 4000 characters". It does not say how long the message is or how
much has to go. The user deletes some lines, sees the same sentence, deletes more, and repeats until it disappears. The
limit is not mentioned anywhere before it is passed.

## Details

`FeedbackSubmission::validate` (`crates/farhelm-proto/src/feedback.rs:71-86`) builds the sentence from the cap alone,
for the message and for the 200-character contact. `FeedbackDialog::problem`
(`crates/gui/farhelm-gui/src/feedback.rs:440-446`) shows it, and `can_send` in `render` disables Send while `validate`
fails.

To verify, read those places. `crates/gui/farhelm-gui/src/feedback/tests.rs`,
`blank_and_over_long_messages_are_refused_before_sending`, pins the sentence.

A fix shows the current length once the message is near or over the cap, for example "7012 of 4000 characters". The
count has to use characters, as `validate` does, not bytes.

Confidence: confirmed from source. Suggested bucket: `other`, a small annoyance on an uncommon path. Possible cover:
none. R-XB4S7 and R-12DR7 set the shared caps, not the wording. An entry in `TODO.md` about including application logs
in feedback would make pasting logs rarer, but it does not address this.

This came from the whole-product user-experience review. It was read from source and not reproduced.
