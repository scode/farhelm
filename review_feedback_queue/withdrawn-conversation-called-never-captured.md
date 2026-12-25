# After Farhelm withdraws a conversation it knew, it says the conversation was never captured

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm can know a session's conversation and offer Restart, and later withdraw the offer, for example because the saved
file is missing. The greyed Restart then gives a false explanation. For an ended session it says that Farhelm never
captured the conversation. For a running one it says Restart becomes available after the first prompt or the first
reply, although there have been many. The user concludes that tracking is broken and does not look for the missing file.

## Details

`restart_offer` in `crates/farhelm-supervisor/src/agent_kind/mod.rs:2518-2590` answers "not captured" both when nothing
was ever reported and when a stored conversation has lost its resumable file. The app then chooses its words only by
whether the session is running or ended (`crates/gui/farhelm-gui/src/session_list/restart.rs:263-285`), and the card of
an interrupted session shares them. The supervisor's own refusal has the same two texts
(`crates/farhelm-proto/src/lib.rs:1864-1880`).

Ways to get there:

- Restart finds the Codex or Grok record missing or changed
  (`crates/farhelm-supervisor/src/service/core/vendor/codex.rs:36-55`, `vendor/grok.rs:54-76`). A missing record also
  raises a notification, which then contradicts the button.
- Restart finds the Pi or OMP file missing or changed (`service/core.rs:8446-8463`). No notification is raised, so the
  false sentence is all that remains.
- The user runs `/new` in Pi. The new conversation has no file yet
  (`crates/farhelm-supervisor/assets/pi-conversation-v1.ts:36`), so Restart becomes unavailable in a session that has
  had many replies.
- The user runs `/new` in Grok Build. Farhelm's live tests pin that the offer is withdrawn right away, while
  `website/src/content/docs/docs/agents/grok.md:80-82` describes only the case where the previous conversation stays the
  target.

To verify, delete the conversation file of an ended Codex test session, press Restart and read the help of the greyed
button.

Fix: add a separate reason for a conversation that was known and cannot be resumed now, and word it that way in the app
and in the supervisor's refusal. For a new conversation without a first reply, say that. Until then, neutral words such
as "Farhelm has no conversation it can resume for this session" would at least be true. Correct the Grok guide in the
same change.

Suggested bucket: other. The state is uncommon and nothing is lost through the words alone, but they are wrong when the
user needs them. Confidence: confirmed from source.

Possible cover: R-1DHJ0 (`CONTRACT/session-view.md`) specifies the words because Farhelm cannot tell a report still to
come from one that never will. That reason does not fit a conversation Farhelm already knew. Triage outcome
`trailing-grok-build-ended-never-captured-wording.md` changed only the words for ended Grok Build 2.x sessions, which
now say that Farhelm couldn't find a saved conversation to resume.

Found by the whole-product user-experience review of the commit above, by reading source and rules; nothing was run.
