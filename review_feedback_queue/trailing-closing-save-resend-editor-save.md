# Closing Save can resend an editor save after the helm has already refused it

Reviewed commit: ee8ef7294a6638d7905fca7dd27083d0d0bb45c9

## TLDR

A rejected credential replacement can be sent again and succeed without another press after the error.

## Details

Review settings-4/l4 at ee8ef7294a6638d7905fca7dd27083d0d0bb45c9 Reviewed commit:
15cb208d8d0a210010c1269da05a4d7abaabf75d (reviewed change, underlying dispatch predates this commit, first failure rule
incomplete).

Under crates/gui/farhelm-gui/src, settings/editing.rs:760-780 orders File types, Notifications and Credentials. With
these drafts approved and Credentials visible, the credential footer still offers Save during File types
(settings.rs:2349-2359, settings/credentials/editor.rs:169-171,437-449). Its independent key at 230-234 lets that write
queue before Notifications. Follow ordered replies File types successful, credential refused, Notifications successful.
The refused write has no loop receipt yet. It leaves a dirty credential with identical revision and name
(settings/credentials/editor.rs:194-207,240-250, drafts.rs:166-172,362-366,392-399). The earlier approval passes
settings/editing.rs:304-308,1014-1027. Now already_saving is false, so 1039-1047 and 491-519 issue a second write.
R-9VCZC forbids automatic replay. Associate a later manual attempt with its queued approval as soon as it starts,
retaining its result until consumed, or block that overlap. Verify that refusal in this ordering stops the sequence and
leaves the reason visible. Revision after source history check. #5104 introduced the already_saving dispatch check.
#7042 still relies on that check to join editor saves.

Suggested bucket: other, rare duplicate save of the same requested value with no established loss. Confidence: confirmed
by source only.

Possible coverage: R-7HPJ6 covers changed drafts, not a failed attempt at the same revision.
