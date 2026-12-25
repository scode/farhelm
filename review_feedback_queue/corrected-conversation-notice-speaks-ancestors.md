# The notification about a corrected conversation speaks of process ancestors and never says whether to act

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent can start a second copy of itself as a helper, and Farhelm may follow the helper's conversation until the main
agent reports. When Farhelm corrects this, the user gets a notification that ends: "Farhelm now follows the conversation
reported by one of that process's ancestors." The user cannot tell which conversation that is, whether Restart is safe
now, or whether they must do something. The notification stays open as if a problem remained.

## Details

The texts for Codex, Grok and custom agents are at `crates/farhelm-supervisor/src/service/notifications.rs:177-215`. The
versions for Claude and Muse are plainer and speak of the process that started the other one. The kind of notification
is left out of those that resolve themselves (`notifications.rs:114-133`), and tests pin both the words and the open
state (`crates/farhelm/tests/e2e/codex_identity.rs:523-526` and `:697-701`).

To verify, read the constants, or let a Codex session start another Codex that reports first.

Fix: say what happened, what is true now and whether to act. For example: "Codex started another Codex in this session,
and Farhelm was following that one's conversation. It now follows the main one, so Restart resumes the right
conversation. You only need to check if you restarted this session earlier." Before promising that it is the main one,
check the comment in the code that says a further ancestor can still report. Consider resolving the notification once
the correction is made and no Restart used the wrong conversation.

Suggested bucket: other. It is wording about something already corrected. Confidence: confirmed from source for the
words; how often helpers report first is not known.

Possible cover: R-VFKDN (`CONTRACT/notifications-notices.md`) prescribes nearly these words for Codex, Grok and custom
agents, so a fix changes that rule as well. It gives no reason for them. R-CSH0B requires the open state. R-S25PS asks
every notification to say what the user can do or what they lose, and this one says neither.

Found by the whole-product user-experience review of the commit above, by reading source and rules; nothing was run.
