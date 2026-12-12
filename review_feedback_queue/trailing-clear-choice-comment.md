# Choice lookup documentation attached to the wrong type

Reviewed commit: 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f

## TLDR

A misplaced comment describes choosing by label where clearing needs a stable ID.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `clear/f1`, log line 6, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/acp.rs:2646-2651`

TLDR: The code's guidance on restoring settings says a label can match even though clear must match IDs alone. Source:
the three existing lines beginning 'The option and value that set `category` to `wanted`' now document CarriedChoice,
directly conflicting with carried_choice's 'Matched by exact choice ID only' at 2661-2664. Move them back to
find_choice.

R-A6JEC differentiates selectors and carried choices.

Bucket other, confirmed source only, documentation regression with no runtime impact.

possible_cover none; proposed_drop false.
