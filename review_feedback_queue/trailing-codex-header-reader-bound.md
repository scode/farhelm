# The Codex header summary and regression test both allow a smaller reader that loses supported conversations

Reviewed commit: 215a8dba69556e5e9441bed40562cb07ae9284eb

## TLDR

A future reduction to 128 KiB could break Restart for a 256 KiB Codex header without breaking the advertised boundary
test or the summary. The current reader uses the correct limit.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `resume-1/l23` at `crates/farhelm-supervisor/src/agent_kind/INTERNALS.md:116-117,619-623`.

Under crates/farhelm-supervisor/src/agent_kind/, R-B30XK summary at INTERNALS.md:116-117 says “The Codex transcript's
first complete record must be root `session_meta` with source `cli`, `exec` or `vscode`, read by a bounded no-follow
regular-file reader.” The added detail at :619-620 says “The record may be up to 1 MiB; other harnesses' first records
are held to 64 KiB.” codex.rs:24,175,220 and its test :621-624,654-666 all use HEADER_BYTES. With a 128 KiB limit, 65537
and 131072 still succeed and 131073 still fails, yet a valid 256 KiB root record now fails. Name the limits in the
summary and pin the 1 MiB and 1 MiB + 1 test sizes independently of production.

Suggested bucket: other, spec and regression coverage only.

Confidence: confirmed by source comparison, no run.

Possible cover: none

Proposed drop: none
