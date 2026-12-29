# A key event can consume the changed Stop warning before it reaches the screen during keyboard recovery

Reviewed commit: 2b8c7e770947c8bffc37be48e1c6580a53838c25

## TLDR

In a very short window, returning by keyboard to a Stop card whose tabs changed can skip the promised one-time view of
the warning.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review consent/l1 at `crates/gui/farhelm-gui/src/approvals/region.rs:712`.

Resolved the lead by tracing GPUI's key path. In crates/gui/farhelm-gui/src/approvals/region.rs:497-514,675-715,966,
choosing the focused header schedules both reveals. After the first draw the deferred update scrolls to the warning,
records the count and restores the Copy ID flag. If a key event arrives before the next display frame,
vendor/gpui/src/window.rs:7254-7257 draws that scrolled state without presenting it. region.rs:724-733 defers the second
scroll immediately. The next dirty frame draws Copy ID before presenting (window.rs:2416-2418). No warning remains due.
region_tests.rs:215-235 can count that unpresented draw as success because window.rs:4865-4868 returns drawn nodes.
Check the two offsets across an intervening pre-key draw. Gate Copy ID reveal on presentation of the changed strip,
retaining card and focus checks, and test presentation. R-ZGZWJ promises a visible reveal. Synthesis revision specifying
impact and test limit: in a short window the user can return to Copy ID with the newly changed zero-to-one tab warning
still offscreen and have to scroll manually. CONTRACT/agent-cli-approvals.md:528-533 requires the automatic reveal. A
modifier change suffices (vendor/gpui/src/window.rs:6965-6968,7254-7266). focus.rs:2082-2085,2116-2136 scrolls back and
refreshes. The earlier draw can then be replaced at window.rs:2398-2419. Per prompt/CONTRACT.md:224-237 a next-frame
callback by itself also precedes redraw, so keep the strip through that redraw.
approvals/region_tests.rs:618-659,700-715 checks a drawn intermediate frame and final focus. The user still has the
summary above the answers and the 700 ms pause (CONTRACT/agent-cli-approvals.md:111-113,
approvals/region.rs:486-488,581-583,639-646). No automatic Allow or change of the answer target follows.

Reviewer priority — other. The brief reveal can be missed, but the card still pauses and requires an affirmative action.
No unintended operation established. Confidence: confirmed by source, no execution.

Possible overlap — R-ZGZWJ, R-613A0
