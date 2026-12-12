# Enter can run the default clear after its warning scrolls out of view

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377

## TLDR

Enter can run the default clear after its discard warning scrolls out of view.

## Details

Recorded in `highest`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `slash/l9`, log line 59, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/direct_agent/slash.rs:732-737`

TLDR: Scrolling down a long command list can leave the default clear active off screen. Enter can discard queued prompts
without a visible selection.

Details: In crates/gui/farhelm-gui/src/direct_agent/slash.rs:250-257,304-330 the first default for a bare slash is
Clear. The bounded list at 671-678,704-737 has wheel scrolling and re-scrolls only on a changed index. Scrolling does
not select a row. view.rs:1619-1646 checks only whether the popover has room, and regenerates default index zero with no
explicit arrow pick. Lines 1233-1242 run it via slash.rs:439.

At tip view.rs:1465-1469,2019-2053 dispatch and discard even while busy.
CONTRACT/helm-connection.md:81-96,310-315,350-357 R-G9KB0 requires ignoring out-of-view targets.

R-P2EH0 explicitly limits the exception to “an item the user highlighted with the arrow keys”. No such action, racing
frame or early key is required.

R-QHC43 permits discard for a chosen clear, not an out-of-view default. Track visibility of the presented selection and
whether it is an explicit key pick.

Check a wheel-scrolled long menu without any arrow keys. No permanent loss of uploaded files claimed.

Bucket: highest.

Confidence: confirmed. Source analysis only, no execution.

possible_cover: none. proposed_drop: false. Basis: cited source and contract above. Synthesis at
f677bd92fbe8e8a2e05117c293808c31e9ce5f61: Shipped route can scroll even with supervisor's smaller cap.
crates/farhelm-supervisor/src/direct_agent/transcript.rs:55 and acp.rs:2753-2767 allow 64 distinct commands, in addition
to three built-ins in slash.rs:250-269, with a 260px cap (slash.rs:86,704-720) and as little as 44px of room (:94).
Shipped Enter invokes view.rs:2951,1451-1469. A ready agent can be busy with locally queued work (:1369-1382,2019-2049).
No background metadata churn, unpresented frames, pointer hover interpretation or explicit arrow target required.

R-P2EH0 CONTRACT/helm-connection.md:350-353 only exempts explicit arrow choices. Distinct from queue q10 (arrow wrap
before presentation), q6 (anchor goes away) and q7 (row reappears). Tests direct_agent/tests.rs:5671-5719,5755-5778
exercise a hidden popover, not an individual scrolled row. Keep highest. Synthesis at
f677bd92fbe8e8a2e05117c293808c31e9ce5f61: A busy agent alone need not queue, but a waiting permission request on a
mid-turn-capable agent does (view.rs:1369-1377,1407-1412,1549-1551, direct_agent/tests.rs:611-652). With room above the
ask for the scrollable menu, the draft containing a slash bypasses :1457-1463 and the visible ask cannot prevent discard
at :2019-2049.

R-QHC43 CONTRACT/direct-agents.md:48-55,238-243 explicitly permits discard in this state for an intentional clear. No
non-mid-turn vendor assumed.
