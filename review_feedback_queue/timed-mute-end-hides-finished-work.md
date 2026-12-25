# Work that finishes during a timed mute is marked as read when the mute runs out

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Before a meeting the user mutes a busy session for one hour. The agent finishes after twenty minutes. While muted, the
row shows a slashed bell and no sign that anything is new. When the hour is up the bell goes away by itself, and the row
looks like any idle session whose result has been read, although nobody opened it. "Until tomorrow morning" does the
same to a whole night's work, while other sessions that finished overnight are marked as new.

The menu says only when the mute ends. A user who relies on the blue unread marks concludes that nothing happened.

## Details

This came from the whole-product user-experience review. It rests on reading the source; nothing was run.

The helm's timer ends a due mute in `expire` (`crates/farhelm-helm/src/session_mute.rs:75-94`). It calls
`unmute_session` (`crates/farhelm-helm/src/store/session_mutes.rs:160-193`), which advances the seen record to the
latest activity, exactly as the manual Unmute does. The row then has nothing newer than its seen record and is drawn as
read idle (`crates/gui/farhelm-gui/src/session_list/status.rs:341`, `unseen`). During the mute the row never shows
unread work either (R-EYMQM), and the turn-finished sound is held back (R-A6A1B), so at no point is the finished work
announced. A session waiting for an answer does break through.

The duration lines read "Ends" and a time (`crates/gui/farhelm-gui/src/session_list/mute.rs:82`). Only the manual
Unmute's help says that it marks the session seen. The documentation says that a muted session reads as seen, not that
this outlasts the mute.

To verify, mute a session with a deadline, advance its activity, run the expiry and read the row. The test
`a_timed_expiry_dates_its_mark_by_the_deadline_not_the_scan` in `crates/farhelm-helm/src/session_mute.rs` pins the
marking.

Fix: when a mute ends by its timer, leave the seen record as it was, so that work done during the mute appears as
unread. Keep marking the session seen when the user chooses Unmute. If the present behavior is wanted, say so in the
duration lines and record the reason in the rule.

Confidence: confirmed from source.

Suggested bucket: `other`. The result is intact, its age is right, and the user asked for quiet. `high` can be argued,
because the unread mark is how finished work is found and the loss is silent.

Possible cover: R-QCJP5 says that when a mute ends, "including by expiry", the helm marks the session seen, and R-5PHKR
describes how. Neither gives a reason or accepts the hidden result. A fix changes both rules.
`late-mute-expiry-marks-later-output-seen.md` and its planned fix concern only output that arrives after the deadline.
