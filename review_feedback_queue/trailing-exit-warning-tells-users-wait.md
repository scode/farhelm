# The exit warning tells users to wait for a launch that cannot deliver their hidden first message

Reviewed commit: 8bf54d0e44da6fdbc9f56c8bf5325e2f91f6d35e

## TLDR

After switching to Command and launching, Cancel and wait can leave the user without any way to get the hidden Agent
message back.

## Details

Review composer-3/l2 at 8bf54d0e44da6fdbc9f56c8bf5325e2f91f6d35e

Synthesis narrows the issue to guidance. The singular wording at desktop/quit.rs:198–204 accurately says a launch is
pending but gives only waiting as advice. The plural explicitly ties the result to one of the messages.
launcher/launch_tests.rs:297–302 verifies the hidden edit while open then switches back before launch.
desktop/tests.rs:2505–2512 checks the waiting advice with an actual wire prompt. Neither covers a pending launch that
omits the edit. Source only. Under crates/gui/farhelm-gui/src/, launcher/launch.rs:338–354 counts any edited prompt in a
held form as pending. Compare launcher/request.rs:667–673,849–864. Command and unsupported agents send none. With that
launch pending desktop/quit.rs:192–204 groups it with submitted messages and advises waiting.
launcher/launch.rs:868–880,1196–1229 retains only wire text on success and drops the form, so waiting cannot save this
draft. Verify by tracing the tab switch in exit_loss_follows_edits_to_a_loaded_prompt through create and success.
Distinguish held unsent drafts from submitted messages and explain that success discards the hidden text even if the
user cancels Quit.

Suggested bucket: other. Incorrect guidance is new. Success discards the dormant draft independently of quitting, so no
incremental data loss established. Confidence: confirmed by source.

Possible coverage: R-WP6AH requires including hidden drafts, but does not require treating them as submitted.
