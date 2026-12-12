# The Cmd+Control test bypasses the Mac’s secondary-click mapping

Reviewed commit: dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f

## TLDR

The Cmd+Control test skips the Mac’s conversion of Control-click to a secondary click.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `link/l27`, log line 87, reviewed `dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f`.

Location — `crates/gui/farhelm-gui/src/direct_agent/tests.rs:2700-2707,2952-2959,2977-2983,3003-3010`

Reviewed commit: dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f, source lines at pin f677bd92fbe8e8a2e05117c293808c31e9ce5f61

TLDR: The new test says Cmd+Control-click opens the address on the Mac. A real Mac converts this gesture into a
right-click, so the transcript does not open it.

Details: At tip direct_agent/tests.rs:3591-3598,3616-3622,3642-3649 expects local opening with Control and Cmd held.
vendor/gpui-pre-macos/src/window.rs:2908-2926,2942-2961 translates Control-left at both edges to a right-button event
with Control removed. direct_agent/view.rs:2589-2609 registers link actions only for Left, so
terminal/tunnels.rs:188-194 never sees that modifier combination for those clicks.

R-99F5K (direct_agent/CONTRACT.md:205-217) says “any other click” and the test explicitly claims this chord. Qualify the
test and promise as primary-click behavior, distinguish direct gesture-helper coverage from native event routing and
leave secondary clicks inert.

Bucket other, confirmed by source, no runtime observation. Caveat: test fidelity and wording, not an unexpected tunnel
for a normal held Control-click.

possible_cover: synthetic input intentionally bypasses platform behavior but the test claims native behavior.
proposed_drop: false. The reviewed revision’s direct_agent/tests.rs:2700-2707 injects Left on both edges and
2952-2959,2977-2983,3003-3010 explicitly expect the Cmd+Control case to open locally. direct_agent/view.rs:2006-2025
handles Left only. The synthetic helper remains unchanged at tip tests.rs:3340-3345.
