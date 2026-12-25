# The OMP guide tells users to start over after a Farhelm update although Restart keeps the conversation

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When a Farhelm update changes how OMP conversations are tracked, running OMP sessions show a notification. The
notification says that Restart picks up the new version and resumes the last conversation Farhelm knew. The OMP guide
says such sessions lose tracking until the user starts a fresh one with Replace or a new launch. A user who follows the
guide gives up a conversation that Restart would have kept.

## Details

The guide's text is at `website/src/content/docs/docs/agents/omp.md:55-57`, under the caveat on Farhelm upgrades. The
notification comes from `reporter_mismatch_text` in `crates/farhelm-supervisor/src/service/notifications.rs`, near line
349. For an older reporter with a captured conversation it says: "Restart starts it again with the current reporter and
resumes the conversation Farhelm last knew." Replace with is named only for a session whose conversation was never
captured, where it is the right advice.

To verify, compare the two texts.

Fix: change the guide to say that Restart picks up the new extension and resumes the last conversation Farhelm knew, and
that Replace with is for a session without a captured conversation.

Suggested bucket: other. It needs an update that changes the extension, a running OMP session and a user who follows the
guide over the notification. Replace removes the Farhelm session, and OMP's own conversation file stays on disk, so the
conversation can still be reopened by its file. If the loss of the session's place in Farhelm were counted as lost work,
this would be highest, because the documentation leads the user there. Confidence: confirmed that the two texts
contradict each other; that Restart does what the notification says was not traced further.

Possible cover: none found. This is a wrong recommendation and more than an outdated description.

Found by the whole-product user-experience review of the commit above, by reading source and rules; nothing was run.
