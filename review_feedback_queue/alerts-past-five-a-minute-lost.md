# When more than five agents need the user within a minute, the rest never alert

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user starts eight agents on similar tasks and steps out. All eight stop for permission in the same minute. The phone
shows five alerts. The user deals with those and believes that is all, while three agents wait. Hours later one more
session waits, and its alert ends with "(and 3 more)", which does not say more of what, which sessions, or that the
count is old.

## Details

`RateWindow::admit` (`crates/farhelm-helm/src/ntfy.rs:367`) drops the sixth attempt in a fixed 60-second window
(`PER_MINUTE`, 44) and counts it. The count has no age and no link to sessions, and `deliver` appends it to whichever
alert is sent next (981). The dropped waits are already marked handled, so they are never queued again. Failed sends
take slots too. The website names the limit; the ntfy form does not.

Fix: when the window opens again, send one alert that sums up the dropped ones that still wait, for example "3 more
sessions are waiting for you", and forget those that no longer do. At the least, mention the limit in the form.

Confidence: confirmed from source, not run. Suggested bucket: `other`: it takes six alerts in one minute.

Possible cover: R-ARH86 (`CONTRACT/notifications-alerts.md`) and R-69TPN
(`crates/farhelm-helm/src/notices/INTERNALS.md`) specify the limit, the drop and that no summary follows. Neither gives
a reason or calls the lost alerts accepted. The plan `status-follows-the-agent` changes how due alerts are taken from
the queue, not this limit.

This came from the whole-product user-experience review of Farhelm at the reviewed commit, which read source,
specification and docs and ran nothing. Current main at the time of recording still has it.
