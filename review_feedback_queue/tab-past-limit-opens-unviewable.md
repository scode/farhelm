# The 33rd shell tab opens but cannot be viewed, and the advice to close one tab can be wrong

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm shows at most 32 shell tabs of one session. When a user with that many opens another, the shell starts, but its
tab says "This session has more than 32 terminal tabs open. Close another tab to view this one." With 34 or more tabs,
closing one is not enough, and closing a tab further along the row never helps. The shortcuts for the previous and next
tab also do nothing from there.

## Details

Bucket: `other`. Few users keep that many shells in one session. Shell tabs survive restarts of Farhelm, so they can
pile up in a long-lived session.

Location: `crates/gui/farhelm-gui/src/terminal/set.rs:148` (`MAX_ATTACHED_TABS`) and `:172-181` (`not_attached_text`).
`follow_tabs` makes a terminal only for the first 32 tabs in the list. The text is the same however many tabs lie before
the shown one, so for the 34th tab it is untrue. New terminal does not look at the limit, and no limit was found in the
helm or the supervisor.

`step` (`set.rs:1434`) returns at once when the shown tab has no terminal, because `home` is then `None`. So a user who
has reached such a tab cannot leave it with the shortcuts.

How to verify: read the places above; `tabs_past_the_bound_are_listed_but_not_attached` in `terminal/set/tests.rs` pins
the notice.

Fix: refuse New terminal at the limit and say so, state how many earlier tabs have to close, and let the shortcuts leave
a tab that cannot be viewed.

Possible cover: R-KGT1P says that the shortcuts skip tabs without an attached terminal, and R-DKAHM says that they do
nothing with "no usable terminal". Neither gives a reason, and neither covers the untrue advice. The queued
`tab-close-error-hidden-from-screen-reader.md` is about reading the same notice aloud.

Confidence: confirmed from source, not executed. From the whole-product user-experience review.
