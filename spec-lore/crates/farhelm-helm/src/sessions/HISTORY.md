# History: crates/farhelm-helm/src/sessions

History behind the rules of the helm's session routes. Read before changing or removing a cited rule; nothing here is a
current rule.

## Schema changes

- undated (R-6VNWV): helm schema 55 added the nullable `preferences.tunnel_consent` column; source: I0317.1

## Protocol changes

- undated (R-EF62Q): protocol 17 added `BrowseDirectory` and `DirectoryListing`, the helm-routed directory browse;
  source: I0344.7

## Decisions

- 2027-01-02 (R-4DZA6) A session can still be listed with its previous agent when the supervisor attaches the next one.
  Use the ID from that attachment even for replay already waiting at the helm.

- 2026-12-31 (R-WBB7X) In plan `agent-replace` the maintainer made an exception for the command line. An agent needs
  both full session IDs to tell the original from its replacement and act on the right one. The app still describes them
  by name.

- 2026-12-29 (R-WBB7X) In plan `session-errors-and-retry` the maintainer chose to keep full session IDs in the helm log
  and tell the user which session to check or delete in plain words. If the host never confirmed the create, the helm
  only knows the original's ID and the user needs to check whether the replacement started before trying again.

- 2026-12-27 (R-B2QVC) The desktop app asks the supervisor to check for work at Stop time when the user did not
  authorize stopping a working agent. This authority belongs to each session even when one question covers a group.
  Omission keeps the previous HTTP defaults. Source is the `confirm-stop-work` plan.

- 2026-12-26 (R-JEEEJ): The same connection error can come from a preliminary read or the Restart itself. The helm marks
  only the latter so the app can say when Restart might have taken effect without changing the HTTP status. Source:
  `uncertain-launch-and-restart-notices`.

- 2026-12-27 (R-C5P91): The maintainer chose to ask about an active or unknown goal even on an interrupted session. An
  ended process says nothing about whether resuming the conversation will start work and spend money. A batch has no
  answer for that individual session. See decision 2 of the `direct-agent-codex` plan.

- 2026-12-08 (R-4DZA6): the maintainer decided that the relay may read each input message's kind and mouse fields while
  forwarding it unchanged, settling the open question between I0301.1 (the helm relays an attachment's messages without
  reading them) and I0563.7 (the terminal path reads a frame's tag and mouse fields); source: maintainer decision
  2026-12-08
- 2026-12-08 (R-Z7VB7): decided on the maintainer's behalf that a trash delete waits the ordinary 20-second host reply
  bound and that no sixty-second deadline exists, settling the open question between I0424.5 ("the ordinary mutation
  deadline is sixty seconds") and the code, which has no such deadline; source: resolved on the maintainer's behalf
  2026-12-08, at their request, as a question needing no product judgment
- 2026-12-08 (R-4DZA6, R-4DGJ9): the maintainer approved extending the relay to the direct-agent stream, reading of each
  direct-agent input message only its `t` tag (never the prompt, answer or setting it carries) while forwarding it
  unchanged; this reconciles the same day's decision above (kind and mouse fields only) with the new stream rather than
  reopening it; source: maintainer decision 2026-12-08, on the planning questions page of the
  `directly-integrated-harnesses-acp` plan
- 2026-12-24 (R-JEEEJ, R-WBB7X): the maintainer decided that every untrue message gets the smallest correction that
  makes it true. A create whose answer was lost after it was sent now gets the timeout's status, and a Replace that
  fails after its new session exists carries a marker saying so; source: triage outcomes
  `launch-lost-host-answer-says-not-launched.md` and `replace-with-says-not-launched-after-create.md`
- 2026-12-24 (R-2ET33, R-TN5FC, R-5KF5P, R-0S4WZ): the maintainer decided that Replace as guarded instead records no
  launch history and no remembered default ("Remember nothing from a copied session"). This replaces the earlier rule,
  under which the guarded answer recorded both as any Replace with does; source: triage outcome
  `guarded-replace-remembers-host-chosen-wrapper.md`
- 2026-12-26 (R-JEEEJ): The app needs to know when the helm is still waiting so it can clear the waiting line when the
  action settles. One marker for the covered routes replaced the Replace-only marker. The 2026-12-24 decision stands for
  a create whose answer was lost. It gets 504 without the marker. See plan `late-action-bell-notifications`, the TODO
  "Report late failures and unconfirmed outcomes of Stop, Restart, Rename, and session creation in the Notifications
  bell." See also the council's recommendation in
  `product-council/decisions/2026-12-25-deletes-finish-or-say-why-review.md`, question 2.
