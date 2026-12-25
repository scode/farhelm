# Putting a missing conversation file back does not bring Restart back, and Farhelm hides the ID it asks for

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A Codex or Grok conversation file is briefly unavailable, for example because its disk was not mounted, and the user
presses Restart. Farhelm refuses and withdraws Restart. When the user brings the file back, Restart stays grey for good.
"Restart with..." then asks for the conversation's ID. Farhelm has that ID stored and shows it nowhere, so the user must
search the agent's own files or start over.

## Details

A refused Restart rewrites the stored conversation as not resumable and keeps its ID
(`crates/farhelm-supervisor/src/service/core/vendor/codex.rs:38-49`, `vendor/grok.rs:50-60`). Only a new report from the
agent makes it resumable again, and an ended agent sends none. A test pins this: "restoring a file alone cannot promote
the stored offer" (`service/core.rs:25371-25480`).

The remaining route is Restart with, which says: "Farhelm doesn't have a saved conversation to resume. Enter its ID or
session file to restart it here." (`crates/gui/farhelm-gui/src/launcher/view/more_options.rs:355-358`). Neither the
refusal, nor the notification (`service/notifications.rs:315-320`), nor this form shows the ID or the file's path, and
the data sent to the app does not include them. A session started from the Command tab does not have Restart with in
this state (`launcher/entry.rs:425-440`), so it has no route in the app at all.

To verify, move the conversation file of an ended Codex test session away, press Restart, move the file back and look at
the menu.

Fix: name the conversation's ID and the expected file in the refusal and in the notification, and fill the ID into
Restart with. A larger change would check the exact file again when the user asks for Restart, which does not need any
polling.

Suggested bucket: other. A file must go missing first, and the conversation can be recovered by hand. Confidence:
confirmed from source and tests.

Possible cover: R-XH7Z4 accepts that Farhelm need not keep every captured field after a definitive failure, and R-4D6R9
says files are not polled. They could be read as accepting that Restart does not return by itself. They do not accept
leaving the user without the ID. R-GAJC1 specifies the restriction for commands without a reason for this case.

Found by the whole-product user-experience review of the commit above, by reading source and rules; nothing was run.
