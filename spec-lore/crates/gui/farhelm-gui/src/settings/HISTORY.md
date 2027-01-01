# History: crates/gui/farhelm-gui/src/settings

Read before changing or removing a cited rule; nothing here is a current rule.

## Credentials

- 2026-12-08 (R-EDHH3): the Codex login file picker, which staged a chosen auth.json outside the text input, was removed
  with agent subscription logins (Farhelm no longer stores or ships vendor OAuth or subscription credentials); source:
  maintainer decision 2026-12-08, planning of remove-oauth-credential-shipping

retired: R-EDHH3

## Leftover-sandbox list

- 2026-11-15 (R-R2Y93): decided that a successful Tensorlake key Test reads nothing, whether the list was healthy or
  failed; source: I0684.10

## Decisions

- 2026-12-30 (R-8WHZV) The `claude-conversation` plan keeps both Claude switches on the Claude Code page. The direct
  page links there so each setting has one control.

- 2026-12-08 (R-8WHZV): decided that a trust or hint-dismissal save made while another preference save is in flight is
  refused with a "try again" reason, and that only the stored dismissal shows, settling the open question between
  I0382.6 (trust saves through the configuration ordering funnel, dismissal through the per-field preference queue with
  a pending dismissal shown) and the code's one operation key; source: resolved on the maintainer's behalf 2026-12-08,
  at their request, as a question needing no product judgment
- 2026-12-24 (R-2JC9M): a credential's inline Delete question can replace its editor's footer row too, since the
  maintainer decided on that day that deleting a saved credential asks in place. Source: triage outcome
  `credential-delete-asks-nothing.md`, executed by the `always-ask-before-hidden-loss` plan.
- 2026-12-24 (R-YBFYG, R-6HJWY, R-PFA82): the waits for the Save and Open panels of Export & import moved from the page
  to an app-wide owner, so they outlive the page and the UI session. The maintainer decided that whatever was dropped is
  reported, and a wait that goes with the page has nobody left to report it. Holding Settings open while a panel is up
  would have fixed the close but not the reset; source: triage outcome `export-panel-outlives-settings-silently.md`
- 2026-12-24 (R-FCTN5, R-6Z0H7): follows from the maintainer's decision that saving a Tensorlake key which can't see
  some of what is recorded asks first. That question keeps Settings open like a refusal, and both key forms share
  whether a check or its question is open, so that neither changes the key meanwhile. Source: triage outcome
  `replaced-tensorlake-key-forgets-live-sandboxes.md`, plan `replaced-key-keeps-sandboxes`.
- 2026-12-24 (R-6EQWQ): the maintainer decided that a refused page Save does not change the page once the user has done
  something else, that its error stays on its own page, and that marking the page in the list is optional. The plan made
  the mark and the stopped close part of the rule for a form that keeps no draft, since nothing else would show the
  failure there. Source: triage outcome `refused-page-save-steals-page-and-focus.md`, plan `settings-pages-keep-edits`.
- 2026-12-24 (R-6Z0H7): a key form hides its result once the other form changes the saved key, by a count kept with each
  result. Triage recorded this without asking, from the maintainer's decision of 2026-11-24 to close or invalidate a
  result whose key changed. The rule had also named test discovery revisions, which do not exist: the account counts key
  changes and answers, and a Test moves neither. Source: triage outcome `key-form-keeps-outcome-of-replaced-key.md`,
  plan `settings-pages-keep-edits`.
- 2026-12-24 (R-YBFYG): the maintainer decided that an import also resets the shared choices that save at once, so that
  a message goes away with what it is about, and that no import counter is added for reads that answer late. Source:
  triage outcome `trailing-config-replaced-stale-refusals.md`, plan `settings-pages-keep-edits`.
- 2026-12-24 (R-8WHZV): the hint band's own Don't show again hides it while its save is out, as the app already did and
  tested. The 2026-12-08 entry said that only the stored dismissal shows; that holds for a choice made in Settings. The
  maintainer's principle that a control may show its own pending choice covers the band's button; source: triage outcome
  `unsaved-setting-rules-disagree.md`.
- 2026-12-27 (R-8WHZV): the maintainer confirmed one folder-trust switch for both Codex launch types and a terminal-only
  hint. The maintainer accepted that with the switch off, the app server itself can save trust for a project without a
  recorded choice before the first message. Source: `direct-agent-codex`, Decision 1 and the 2026-12-27 decision on
  automatic folder trust.
- 2026-12-27 (R-4ZHP5, R-FCTN5, R-6EQWQ): one press can start several saves. Treating the start of each save as a fresh
  press would let a later reply interrupt typing that began while an earlier save was out. Only asking to close again
  renews the request to see the page. The same unseen refusal mark covers both ways of saving a form that drops its
  refused draft. Source is plan `stay-put-on-close-save`.
- 2026-12-27 (R-8YPQ2, R-6EQWQ) Keeping a refused checkout edit still leaves a clean form when the reload finds exactly
  what the user typed. The unsaved-changes dot then goes away, so the unseen refusal mark still matters. Source is plan
  `retain-refused-checkout-edits`.
- 2027-01-01 (R-FCTN5, R-6EQWQ) Credentials can appear briefly between two saves, before a later failure takes the user
  to another page. That frame doesn't count as seeing the report. Returning focus to a control down the page can hide
  the hosts again in a short window, so Close recovers lost focus in the footer. From plan
  `unseen-credential-delivery-report`.
