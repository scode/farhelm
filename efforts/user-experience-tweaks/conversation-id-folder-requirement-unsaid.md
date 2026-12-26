# The Conversation ID field does not say the session must start in the conversation's own folder

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Under More options a user can paste a conversation ID to continue an earlier Claude conversation. Claude finds a
conversation only when it is started in the folder where that conversation took place. If the launcher has another
folder selected, such as the last one used, the session starts and ends with Claude saying that no conversation was
found. The ID is correct, so the message is puzzling. Neither the field nor the docs mention the folder.

## Details

Bucket: `other`. Nothing is lost, and a second attempt in the right folder works.

The field's help (`crates/gui/farhelm-gui/src/launcher/view/more_options.rs:76-79`) says only "Resume Claude Code using
this Conversation ID (this launch only)." The docs page `website/src/content/docs/docs/using/start-a-session.mdx:73`
says that Farhelm passes the value on without checking whether the conversation exists. `stop-restart-resume.mdx:84-85`
suggests Clone for starting in another folder, which invites the same mistake for someone who adds the old ID.

The test in `crates/farhelm/tests/e2e/real_agent_capture/drift/capture_timing_hooks.rs:411-431` shows that Claude exits
when it does not find an ID.

Verify: take the ID of a real Claude conversation, start it from another folder, and read the pane. Check the other
agents too, since some keep conversations independent of the folder.

Fix: for agents that need it, add to the help "Choose the folder the conversation was started in." and one sentence to
the docs.

Possible cover: R-EKYNT specifies that the value is passed through unchecked. It does not say that the user need not
know about the folder.

Confidence: likely. The missing guidance is confirmed from source and docs. That Claude searches only the current
folder's conversations is general knowledge about Claude Code and was not checked here.

This finding came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. It rests
on reading the source; nothing was run.
