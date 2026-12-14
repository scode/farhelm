# R-PRYFD summary omits required warning fields and narrows outstanding uploads to in-flight

Reviewed commit: 83806decb6fa6040b94277bdd9f41298f538a006

## TLDR

Spec text: the summary of the 32-attachment limit for directly integrated agents leaves out that the refusal warning
must state how many files were refused and how many slots were free, and says "in-flight uploads" instead of counting
queued and checking items too.

## Details

Bucket: `other`. From the trailing review of
`f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### R-PRYFD summary omits required warning contents and narrows queued uploads to in-flight

Reviewer record `acp-attach/f1` (finding, log line 1); location: `CONTRACT/attachments.md:21-23`.

Reviewed commit: 83806decb6fa6040b94277bdd9f41298f538a006 Suggested bucket: other Confidence: confirmed Proposed drop:
none Possible cover: none TLDR: The product specification's summary of the 32-attachment limit for directly integrated
agents leaves out what the refusal warning must tell the user and refers only to in-flight uploads rather than also
counting queued or checking items, making the summary weaker than its own detail section. Details: Under
.agents/spec-compliance-review.md ("Checks beyond the verdicts" -> "Spec edits"), every summary line must be true and
conservative on its own so a reader following only the summary never breaks the rule, and a detail section must not add
a new obligation.

In CONTRACT/attachments.md:21-23, the summary states: "- R-PRYFD: A directly integrated agent's prompt accepts at most
32 attachments, counting existing chips and in-flight uploads; a drop or paste that exceeds the remaining slots is
refused whole before uploading any file, with a visible warning."

In CONTRACT/attachments.md:116-120, the detail section states: "Existing chips and outstanding uploads (including items
being checked or queued) each occupy a slot until the upload fails or its chip is removed. When a drop or paste exceeds
the remaining slots, Farhelm refuses the entire batch before uploading any file and shows how many files were refused
and how many slots were free, so the user is never left guessing which subset uploaded (desktop admission and layout
details are in R-1S9PD)."

Three discrepancies between summary, detail, and behavior (confirmed by source and spec analysis):

1. New obligation only in detail: the detail requires showing how many files were refused and how many slots were free,
   whereas the summary says only "with a visible warning" (without naming those fields or pointing to detail). By
   contrast, R-DYVZK in CONTRACT/attachments.md:58-59 names its required fields and points to detail, and R-1S9PD in
   crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:57-59 names the refused count and limit in its summary.
2. Narrower wording in summary: the summary says "in-flight uploads" rather than "outstanding uploads (including items
   being checked or queued)"; someone following only the summary could count only the single active upload and omit
   queued items or directory checks.
3. Minor omission in detail: "until the upload fails or its chip is removed" omits that submitting a prompt clears
   existing chips and frees their slots (while leaving outstanding uploads occupying slots for the next draft, as
   R-1S9PD specifies).

Verification: Inspect CONTRACT/attachments.md:21-23 and 114-125. Fix: Update R-PRYFD's summary to say "counting existing
chips and outstanding uploads (queued, checking, or uploading)" and "with a visible warning naming how many files were
refused and how many slots were free" (or add "(details in detail)"), and note in the detail that submitting a prompt
frees the sent chips' slots.

### Provenance

Trailing code review of `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `acp-attach/f1` (finding), group `acp-attach`, findings log line 1
