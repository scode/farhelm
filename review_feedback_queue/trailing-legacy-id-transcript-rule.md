# Pre-Stop upgrade rule promises a transcript check even for historical bare IDs

Reviewed commit: dcf196a7c478c897bf6e8693040099d2698f20ef

## TLDR

The spec gives conflicting guidance about whether Restart checks for a saved file on older sessions.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `resume-2/l1` at `crates/farhelm-supervisor/src/service/capture/CONTRACT.md:91-93`.

R-G0FD4 says “Claude’s Restart keeps checking the transcript file”. A pre-Stop launch with an existing bare ID has no
path. Stop support already existed before locator storage (git show
3946dd79d^:crates/farhelm-supervisor/src/service/core/vendor/positional.rs, CLAUDE). Even a same-ID SessionStart with a
path stays bare at crates/farhelm-supervisor/src/service/core/vendor/positional.rs:235-243 and skips the check at
service/core.rs:13880-13906 per service/core/INTERNALS.md:269-272. See service/core/tests/claude_pin.rs:970-1009.
Qualify the new clause to cover only captures with a stored path, citing R-D91AD.

Suggested bucket: other, spec contradiction only

Confidence: confirmed by source

Possible cover: R-KFY26 explicitly excepts plain IDs, which is what the summary must preserve.

Proposed drop: none
