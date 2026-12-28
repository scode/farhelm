# The overwrite-check summary omits the prohibition on starting a configured filesystem monitor

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A future implementation could follow the short rule and unexpectedly run the user’s monitor in the hidden checkout
during inspection. The current code suppresses it.

## Details

### Source from `checkouts/f3`

Change under review: 0803297c0ffc275c255fa8eb8817184ce7a6030c.

Location: `crates/farhelm-supervisor/src/checkouts/INTERNALS.md:92`

crates/farhelm-supervisor/src/checkouts/INTERNALS.md:92–94 (R-WM8AM) specifies which files cause fallback but :431–439
also forbids running a configured fsmonitor, smudge filter or hook during inspection. A plain two-tree dry run without
the override satisfies the summary yet starts the configured program, the explicit premise at
crates/farhelm-supervisor/src/launch.rs:7950–7982. Compare spare_take.rs:164–179. Include the silent check’s execution
constraints in the summary, preserving the clean-filter allowance.

Suggested bucket: other, specification only.

Confidence: confirmed from source and rule comparison. Test premise read, not executed.

Possible cover: R-N2WX2 mentions clean filters but does not address fsmonitor.

Proposed drop: none. Adding the exact rule comparison. Summary “Gitfiles, bare repositories, redirected directories and
leftover alternates refuse a take; hooks and filters stay. Changed or untracked files refuse it when the update would
overwrite them (ignored files aside), not merely for being there.” Detail “The check runs no smudge filter or hook
there, nor a program set as `core.fsmonitor`.”
