# Discarding a page still queued in a closing Save does not withdraw it

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

With drafts on several pages you answer Save to the close question and, while the first save is out, open another listed
page and press Discard. For the checkout fields and the Tensorlake key, Settings then stays open with no error and later
drafts stay unsaved. For file types that were never set, the default list is stored as if you had chosen it.

## Details

Bucket: `other`. It needs input within a helm round trip and loses nothing typed; the lasting effect is a default stored
as an explicit choice.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-settings-core-2/l6`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: The 'Races a person would have to win inside a sub-second window' filter is close, but
storing the default file types as an explicit choice is a lasting wrong state. R-7HPJ6 keeps new or changed drafts; it
says nothing about a discarded one.

Location: `crates/gui/farhelm-gui/src/settings/editing.rs:707`.

page_answers offers Discard whenever no form of the shown page is saving, so a queued form qualifies. discard_page
restores the form, but DraftInput::discard (crates/gui/farhelm-gui/src/drafts.rs) and NtfyAlerts::discard
(crates/gui/farhelm-gui/src/settings/ntfy.rs:867) leave edit_revision as it was, so advance_loop finds approval.permits
still true and dispatches the form. It never asks whether the form is still dirty. Then: CheckoutField::save returns
false for an untouched draft (crates/gui/farhelm-gui/src/settings/checkout_field.rs, `allowed`), and TensorlakeKey::save
returns false for an empty key (crates/gui/farhelm-gui/src/settings/tensorlake_key.rs:464), which dispatch_edit turns
into edit_finished(saved = false), the refusal path, ending the loop. FileTypes::save has no touched check and sends the
restored text, DEFAULT when unset (crates/gui/farhelm-gui/src/settings/file_types.rs, save()). The preamble sends null
for its default and ntfy sends back its stored form, both harmless.

Verify: drafts in ntfy and a checkout field plus a later form, Close, Save, hold the ntfy reply, Checkouts, Discard,
reply.

Fix: count a discard as a revision, or skip a clean form in advance_loop.

Confidence: confirmed by source, timing not observed.

Possible cover: none; R-7HPJ6 says new or changed drafts stay, and a discarded one is neither to be sent nor a failure.
