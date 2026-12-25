# After unmuting, a running session stays among the idle and finished ones

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user muted a session and now unmutes it because they want to follow it again. Its status dot turns green, but the row
stays where it was, below, among the idle and finished sessions. It comes back up only when the agent stops and starts
again, which can take hours on a long task. The menu describes this order as "Active sessions first". A mute that runs
out by itself has the same effect.

## Details

`is_active` (`crates/farhelm-helm/src/aggregate.rs:249-254`) counts a running session as active only while it has no
frozen order position (`activity_order_hold`). A mute sets that position, and it stays after the mute until the next
observed start of work. The promise is the menu's text at `crates/gui/farhelm-gui/src/session_list/order.rs:146`.

Verify with a running session: mute it, unmute it, and look at the order under Recently active.

A fix releases the frozen position when the user unmutes. A smaller one lets an unmuted running session rejoin the
active group and keeps its old position inside that group.

Confidence: confirmed from the rule and the sorting code, not observed. Suggested bucket: `other`.

Possible cover: R-RHKJX (`CONTRACT/session-list.md`) says that ending a mute keeps the row "with idle and ended sessions
on its frozen key until the next observed work start, even if running". It specifies this behavior with no reason and
does not call it accepted. If there is a reason, such as keeping rows from jumping, the rule should state it.

This comes from the whole-product user-experience review.
