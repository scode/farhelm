# The CLI module relies on an unrelated shared owner to route the Mac session limit exception

Reviewed commit: 1f522ff2aa7a3f8827f7a434cfa1def1ae6c99ca

## TLDR

The rule about the file limit Mac sessions inherit reaches startup reviews only indirectly.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tunnels-1/f1` at `crates/farhelm/CONTRACT.md:5-13`.

Clarification after routing main.rs alone. scripts/spec-for crates/farhelm/src/main.rs includes session-creation via
crates/farhelm/src/agent/CONTRACT.md:5, a shared owner, and the supervisor contract as a dependency. No current omission
in that combined listing. The binary itself calls the helper at crates/farhelm/src/main.rs:2558 for both supervisor
paths and controls R-06JRG's exception (CONTRACT/session-creation.md:610-617), yet crates/farhelm/CONTRACT.md:5-6
declares neither the rule nor the part. As required by Manifest honesty, pin R-06JRG there independently as in
crates/farhelm-supervisor/CONTRACT.md:5. Point the R-06JRG summary at :151 to its exceptions so SSH defaults do not
override the Mac limit.

Suggested bucket: other, manifest completeness only.

Confidence: confirmed.

Possible cover: indirect coverage via agent shared ownership

Proposed drop: none
