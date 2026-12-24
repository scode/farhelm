# No test checks that an uploaded file's name reaches the host

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a user drops report.pdf into a session, the file should land on the host under a name based on report.pdf. If the
helm lost that name, every upload would get a generated name, and no automated test would notice.

## Details

Bucket: `other`. A test gap; the shipped code forwards the name.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-hosts-3/f3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/uploads.rs:470`.

`upload_attachment` passes q.filename to `begin_upload` (`uploads.rs:194-196`). The happy-path route test sends
?filename=screenshot.png, but its scripted peer destructures BeginUpload with `..` (`uploads.rs:470-477`), so the
received name is never compared; the published path it returns is fixed text from the peer. The zero-byte test does the
same with empty.txt. The only route test that looks at the name is
`upload_attachment_absent_filename_forwards_as_the_empty_proposal` (`uploads.rs:1745`), which expects "" and so passes
if the handler always forwards an empty name. Neighboring tests stop on either side of the handler:
`crates/farhelm-helm-client/src/transfers/tests.rs:443` and 723 check only the outgoing request line,
`crates/farhelm-helm/src/client.rs:8123` calls the client directly, and
`crates/farhelm/tests/e2e/attachment_uploads.rs:233-316` builds BeginUpload itself.

Verify: read those tests.

Fix: bind `filename` in the happy-path peer and assert it, using a percent-encoded name so that decoding is covered too.

Confidence: confirmed from source; not executed.

Possible cover: none.
