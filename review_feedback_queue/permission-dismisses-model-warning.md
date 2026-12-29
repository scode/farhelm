# Changing Permissions removes an unrelated reconnect warning about a lost model change

Reviewed commit: dfd616578b8ccd5614240c7b007510058ea1bf9c

## TLDR

After reconnecting, changing permissions erases the warning that a model change may never have arrived, even if the
permission change then fails.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review approval-ui/l9 at `crates/gui/farhelm-gui/src/direct_agent/action_notes.rs:184`.

In crates/gui/farhelm-gui/src/direct_agent/action_notes.rs:433-460,484-527 an idle same-run snapshot with the old model
and no wait keeps a shown warning. Compare tests/action_notes.rs:953-975 which checks this case for an effort change. An
idle ready chat with a live permission offer can pass view.rs:7175-7217 with that warning. Dispatch at 7228-7249 calls
action_notes.rs:183-189 before the reply. Lines 166-169,152-156 remove all shown entries including the model warning at
128-132. CONTRACT.md:327-331 R-A70GF says a sent setting change clears only its own part. Preserve unrelated entries as
setting does at 214-225 and retain permission-specific receipt handling at 195-210. Compare
tests/action_notes.rs:931-951 which never exercises Permissions.

Reviewer priority — other, lost diagnostic following an interrupted command. Confidence: confirmed by source, no
execution.

Possible overlap — CONTRACT/direct-agents.md:1268-1275 R-QHC43 generally mentions the next action but points to R-A70GF
for the specific rule.
