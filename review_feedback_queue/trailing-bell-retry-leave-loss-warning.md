# Bell Retry can leave the loss warning beyond keyboard reach under a tall host title

Reviewed commit: 5e79128d8ba00e41acbca9c422d261e51e204e1c

## TLDR

Unverified after investigation. With a long host name and a short window, a keyboard user can reach Delete permanently
but cannot scroll to read the warning about losing work.

## Details

Review navigation-6/l6 at 5e79128d8ba00e41acbca9c422d261e51e204e1c

Under crates/gui/farhelm-gui/src, trash.rs:467-481,615-618 and trash/dialog.rs:1096-1118 use a wrapping checkout and
host title above a text-only warning, with no Question::scroll_stop on the centered path. The full unaliased SSH
destination can reach 4096 bytes (crates/farhelm-helm/src/aggregate.rs:124-140, store.rs:3287-3296,3320-3325). Compare
bootstrap.rs:66 and components/dialog.rs:507-518,527-557,711-736,832-847 with theme.rs:628,632. The header cannot
shrink. The body can shrink to 36 pixels including 40 pixels of vertical padding. Scrolling the outer card to the
answers does not scroll this inner body. prompt.rs:374,1402-1410,1448-1451 and components/dialog.rs:168 leave no named
stop, and neither answer is inside the body to drive its scroll keys. This breaks CONTRACT/keyboard-focus.md R-W4PPP and
R-A06TZ. Give the centered question a labelled scroll stop at trash.rs:617 and account for oversized titles, e.g. put
long identities in the scrollable body. Verify against the minimum window and a wrapped name with Tab and Page Down.

Suggested bucket: other, rare keyboard access problem, no evidence of an unintended dispatch. Confidence: likely by
static inspection. Exact clipping depends on rendered title dimensions and an unusually long working SSH destination.

Possible coverage: components/CONTRACT.md R-KNSJK describes the opt-in stop. No exception for this question.

Classification clarification: the absent scroll stop is confirmed. host_text.rs:1807-1813 forwards the title sentence
unchanged. The store limit does not establish actual connected title dimensions. A layout measurement with a supported
long host name showing the warning extends beyond its body's viewport would settle user-visible clipping. No runtime
checks.
