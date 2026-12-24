# Two size-limit tests for the release checksum files would pass with the limit they name removed

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

No direct harm to users today. The early size checks could be lost in a later change and the tests would stay green.

## Details

Bucket: `other`. Test strength only; the shipped code behaves as intended today. The limit applied while streaming is
tested properly.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-payloads-1/c3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/provisioning/release_payloads.rs:3704`

- (1) `oversized_cached_control_files_and_markers_are_a_miss` (`release_payloads.rs:3704-3745`) claims the cached files
  are 'refused before they are read'. Its fillers are 'x' bytes and zeros. Without the length check in `read_capped`
  (:1426-1432) the control files would still fail their signature and the marker would still differ from the digest, so
  each leg would still be a miss. (2) `an_oversized_sha256sums_is_refused_from_its_content_length` (:2798-2819) claims
  refusal 'before its body is read'. Without the Content-Length check in `fetch_capped` (:528-532), the streamed
  `append_capped` check (:536-541) returns the same `oversized_refusal` text, so the assertion still holds. The fixture
  already has `Override::DeclaredLength`, which announces a length and never sends a body; the asset test uses it.

Fix: use `DeclaredLength` for (2); for (1) test `read_capped` directly, or pad an otherwise valid marker past the limit
with whitespace.

Confidence: confirmed from source.
