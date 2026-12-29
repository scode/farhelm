# A local refusal closes the row’s Retry question but keeps the bell’s identical question open

Reviewed commit: 5e79128d8ba00e41acbca9c422d261e51e204e1c

## TLDR

If the checkout becomes unavailable while the user reads the question, confirming in Trash discards the question and
moves focus back. Retry now keeps the question open with a reason.

## Details

Review navigation-6/f3 at 5e79128d8ba00e41acbca9c422d261e51e204e1c

Under crates/gui/farhelm-gui/src, trash/dialog.rs:283-304 uses a one-shot answer. prompt.rs:974-982 closes it before
trash.rs:659-686 can reject a changed connection, busy host or unavailable checkout. In contrast trash.rs:616-633
reports a failed attempt inside the bell question. prompt/CONTRACT.md R-GYPW2 and R-VMEW7 require a known failure to
stay in the question with focus retained inline. CONTRACT/global.md R-KJ5VF requires the same operation to behave alike.
trash/dialog/tests.rs:467-480,537-558,2398-2410 actually require disappearance on refusal. Use an inline fallible answer
preserving the pre-press focus target for entry selection, settle on local admission, and update these assertions. Leave
ongoing cleanup dismissible per R-RDTK2.

Suggested bucket: other, visible refusal but inconsistent recovery. No request is sent. Confidence: confirmed by source

Possible coverage: R-3Q9K1 and R-RDTK2 cover starting work and keeping Trash closable, not a pre-dispatch refusal.

R-GYPW2 already applied at the reviewed commit. prompt.rs:2046-2085 confirms that the existing inline fallible helper
lacks an explicit opener. Preserve prior_focus by providing a fallible variant with an opener through ask_inline_inner.
Local refusal is definitive before any command, outside the exception for uncertain outcomes. The bulk path already
closed its question on refusal before this commit. This record is about extending that behavior to new single-entry
questions.
