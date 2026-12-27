# Retained text defaults bypass the desktop transcript’s 2 MiB limit

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

A long session can keep much more form text in memory than the desktop promises.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-4/l8` at `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:3022`.

Confirmed by crates/farhelm-supervisor/src/direct_agent/acp/elicitation.rs:867-880,986-1004. Each answered field keeps
its full definition including the original text default even if skipped or replaced.
crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1487-1497,3011-3032 counts the submitted answer and labels but
omits that default. R-9AFFA (INTERNALS.md:441-448) bounds live text independently of snapshots. Sum retained bytes for
repeated forms with long defaults and short replacement answers. Charge the retained defaults and IDs or discard unused
metadata before storing.

Suggested bucket: other, memory overhead during sustained use.

Confidence: confirmed.

Possible cover: none

Proposed drop: none
