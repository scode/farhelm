# Both Mac startup summaries permit a smaller raise and silent failure despite the required target and diagnostic

Reviewed commit: 1f522ff2aa7a3f8827f7a434cfa1def1ae6c99ca

## TLDR

A future implementation following the startup summaries could leave Mac users short of files for their tunnels or omit
the warning that explains why.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tunnels-1/l7` at
`crates/farhelm-supervisor/CONTRACT.md:38-39,64-65 and crates/farhelm-desktop/INTERNALS.md:39-40,195-196`.

R-HS9EM summarizes “On macOS a supervisor raises its own soft open-file limit at startup, best effort, and the sessions
it starts inherit it.” Its detail requires “The new limit is 10240, or the hard limit when that is lower, and never less
than the limit found. When it cannot be raised, the supervisor logs that and runs with what it has.” R-5EKAR summarizes
“On macOS the app raises its own soft open-file limit, best effort, before it starts the embedded helm, which holds one
descriptor for every tunneled connection.” Only its detail says “The new limit, and what happens when it cannot be
raised, are those of R-HS9EM.” Raising 256 to 512 under an unlimited hard limit satisfies both summaries yet violates
both details. Silently continuing on syscall failure also omits the required log. Include target, hard-limit clamp,
never lowering and logging in the supervisor summary and explicitly refer to that policy in the desktop summary. Current
open_files.rs:20-43,53-66 implements it. This concerns rule text, independent of CLI routing.

Suggested bucket: other, spec maintenance.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
