### What this was about

You could see checkout A in Trash, press Delete all and get a question about checkout B if a refresh swapped them. With
the same count and total size you might never notice. Confirming would permanently delete B's folder, including any work
you had not saved elsewhere.

### Things you should know

Delete all across reachable hosts and Delete all on a single host now ask only about the checkouts shown before the
press. If the selection, connection, host name or totals changed, or a required listing is still loading, the press does
nothing. Wait for the current list and press again. Checkouts already being removed stay out of the question. The
existing delay after rows move still applies only to individual row buttons.

The first draft reached the original limit of about 100 lines before it had direct tests for a held click, a pending
read and a host reconnect. Strict Clippy also stopped in unrelated protocol code. The landing monitor approved about 160
lines to cover those cases and allowed two existing warnings for this plan. The final code, comments and tests total 165
changed lines. Both buttons have all three tests.

### Open questions and possible follow-ups

No product decisions remain. I left the large enum variants and unnecessary test clones alone because they are outside
Trash. The approved lint exceptions apply only to this plan.

### PRs

- [#7271](https://github.com/scode/farhelm/pull/7271/changes) keeps both bulk deletion questions tied to the checkouts
  you saw.

### Checks run, reused and skipped

On Linux the recorder ran `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^trash::/)'` with four slots and no
retries. All 91 passed without runtime skips on f64013af0a5f, the same tree as 536c136a3496
(06f9c8c7-5a89-4248-a8cb-498b49b1a762). Both earlier 90-test runs passed before the additional cases. All 91 also passed
in the first expanded run (2e831ca7-312c-458d-99fb-03caccbf2ab6). I reran them after adding the unchanged-list
comparison and avoiding work on unavailable buttons. Rebase brought in template editing, provisioning and hook changes
independent of Trash. Only the triage archive conflicted. I kept both sets of entries.

GUI Clippy passed for all targets with warnings as errors except `large_enum_variant` and `cloned_ref_to_slice_refs`.
Inspection found neither pattern on changed lines. Rust formatting, diff, changed Markdown including the appended
archive entry, changelog, test delays and spec structure passed. I reused the instruction check from 3c368ae7d19c
because no file names, headings or instructions changed afterward. Two unrelated plan citations and 365 existing spec
warnings remain outside the change. Skipped the workspace suite and screenshot comparisons because only Trash input
handling changed.

### Review gate

Independent Opus review found the missing cases. The tests now check that the same click opens a question when the
listing stays unchanged. The whole-stack spec review was clean at 536c136a3496. Skipped wording review because no in-app
text changed.
