# Adding a host during a bulk Restart/Replace drops sessions with a message that sounds like waiting

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

After a reboot a user restarts ten sessions together. While they come back, the user opens Add host and presses
Continue. Each session whose turn comes while Farhelm is checking the new host gets the message "Restart: Wait for the
host change to finish".

That reads as if the session will start once the host change is over. It will not. It has been dropped from the batch,
and its mark is cleared. Later the user finds those sessions still ended.

## Details

At each turn `advance` (`crates/gui/farhelm-gui/src/session_list/bulk.rs:1257-1325`) checks whether a host change is
running (`waits_for_host_change`, about line 796). If so, it leaves the session out and goes on with the next one.
`refuse_for_host_change` (`crates/gui/farhelm-gui/src/session_list/menu.rs:913`) writes the line, using a text made for
the help of a disabled button (`HOST_CHANGE_IN_FLIGHT`, `crates/gui/farhelm-gui/src/launcher/launch.rs:395`).
`finish_batch` then clears the mark. Other omissions in the same batch say "Not started".

The test `a_host_change_that_begins_mid_batch_holds_back_the_rows_still_waiting`
(`crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs:797`) pins the line. Its comment says that the session
waits for the host change, although nothing sends it afterwards.

How to verify: read that test. Nothing is sent for the second session after the host change ends.

Fix: keep the queue and go on when the host change ends. The smaller fix is to say "Not started because a host was being
changed. Try again." and to keep the mark.

Possible cover: R-T6SEX says that a session reached in that state "is not sent". It specifies the drop and says nothing
about the words.

Suggested bucket: other. It needs two activities at once, and nothing is lost. Confidence: confirmed from source and the
test.

From the whole-product user-experience review at the reviewed commit. Everything here comes from reading the source, the
tests and the rules. Nothing was built or run. The behavior is the same on `main` at `f3cacd97a`.
