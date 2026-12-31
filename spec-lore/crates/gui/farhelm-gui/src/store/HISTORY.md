# History: crates/gui/farhelm-gui/src/store

Read before changing or removing a cited rule; nothing here is a current rule.

## Per-device settings became helm preferences

- 2026-11-13 (R-ZX8CM): maintainer decision: the settings the old app kept per device (appearance, sidebar width, host
  rail, status sounds, terminal text size) became helm preferences in the new app, so they return with the new snapshot
  after a reset; source: I0069.9
- undated (R-ZX8CM): at the frozen revision SPEC_impl remarked that SPEC.md no longer called the sidebar width,
  appearance, terminal text size or status sounds per device but still called the host rail per device; that remark was
  already stale, since SPEC.md listed the host rail's expansion among the shared helm preferences and
  `crates/farhelm-proto/src/ui_channel.rs` has the `host_rail_open` preference; source: I0069.10

## Port provenance

- undated (R-KDK16, R-NY4Y2): the prototype had five confirmed and one candidate missed-notification bugs, found by
  review or by turning caching on, never by its own tests (the prototype's REPORT.md, "Missed-notification bugs"); this
  is why caching goes only through the wrapper; source: I0198.1
- undated (R-7P3DR): the busy (not disabled) Save keeps the old app's Save behavior; source: I0148.8
- undated (R-NFHE1): busy lines with their own wording are those ported verbatim from the old app (the terminal's
  "Another tunnel action is still waiting"); the shared busy reason is for lines that had no old-app wording; source:
  I0143.4

## Decisions

- 2026-12-08 (R-51HMW): decided that the terminal text size is a second value held ahead of the store, beside the
  sidebar width, settling the open question between I0054.2 and I0085.3, I0085.4; source: resolved on the maintainer's
  behalf 2026-12-08, at their request, as a question needing no product judgment
- 2026-12-08 (R-51X61): decided that a completion closing its own subject (a successful save closing its dialog) does
  not ask whether the user moved on, settling the open question between I0141.4 and the code's own docs and behavior;
  source: resolved on the maintainer's behalf 2026-12-08, at their request, as a question needing no product judgment
- 2026-12-23 (R-QDXYX): maintainer decision: the undo history lost when a field turns read-only for a save is accepted,
  rather than overriding GPUI Kit to keep it; source: the upgrade to GPUI Kit 1.1.0
- 2026-12-24 (R-51HMW, R-H800G, R-Z9VG6, R-KG94Z): the maintainer decided on one principle: a control may show its own
  pending choice until the save's reply, and an unsaved choice never applies outside that control. This replaces the
  2026-12-08 decision, which allowed only the sidebar width and the terminal text size to show early; many switches and
  the list's queued preferences contradicted it. The plan kept the layout values that the app applies at once on purpose
  (sidebar width, terminal text size, Compact, a group's collapse, the host rail's expansion) as named exceptions, as
  the finding asked; source: triage outcome `unsaved-setting-rules-disagree.md`.
- 2026-12-24 (R-B403W): the rule now names Trash's notice for a delete it couldn't confirm as an exception. The notice
  is older than the exception, which the rule had never mentioned; letting a later listing settle it came with the
  triage outcome `trash-delete-warning-never-clears.md`; source: the `trash-counts-and-warnings` plan.
- 2026-12-26 (R-B403W): The early lost Restart answer stays with the ordinary operation result. Unlike a request still
  waiting at the deadline, it has no later reply to watch for. Source: `uncertain-launch-and-restart-notices`.
- 2026-12-26 (R-B403W): The exceptions now include a session action's waiting line and the Rename editor that stays open
  for its result. The rule also names the existing notices for Stop and suspend and an environment session's Delete, and
  the launcher's warnings about uncertain outcomes. None tracks a command across a window reset. Source was plan
  `late-action-bell-notifications` for the TODO "Report late failures and unconfirmed outcomes of Stop, Restart, Rename,
  and session creation in the Notifications bell." See also the council's recommendation in
  `product-council/decisions/2026-12-25-deletes-finish-or-say-why-review.md`, question 2.
- 2026-12-26 (R-51HMW, R-H800G): the maintainer's request to keep the open session read while its automatic mark is in
  flight adds one exception to the 2026-12-24 decision alongside the layout values. Source was the `TODO.md` entry for
  plan `sidebar-width-drag-and-read-state`.
- 2026-12-26 (R-6HJWY, R-1ZM6T): the rules now name uploads. Uploads were never in the operation store, and dropping
  their task always ended the transfer. Their queue needs an order, shared turns with recordings and a slot count, which
  a store keyed for one request at a time doesn't give. See plan `background-file-uploads`.
- 2026-12-26 (R-H800G): a waiting form may outlive the session it names, so it keeps the title at open for that case.
  Source: the TODO to name the original session, plan `menu-escape-focus-and-waiting-forms`.
- 2026-12-28 (R-H800G): the loss check may keep whether a session last offered a message to copy, since a filter can
  hide the row before Quit or Replace checks it. Source: plan `visible-quit-warnings`.
- 2026-12-28 (R-B403W): permission changes and a `/clear` that restores permissions are helm commands rather than chat
  input, so their uncertain outcomes joined the list. Source: plan `prompt-setting-help`.
- 2026-12-29 (R-H800G): a filter can hide a chat before the user starts a clear. The outbox may keep the host ID so a
  takeover still reaches that chat. See plan `host-takeover-mid-clear-hold`.
- 2026-12-30 (R-H800G): the Delete notice band names a session that is already gone, so it may keep the title and host
  name from when the request was sent. Source: plan rail-notices-and-checkout-trash.
- 2026-12-31 (R-B403W): the uncertain result of a manual compaction joined the list. Its refusal goes only to the chat
  attachment that asked, so a reconnect loses it for good. Source: plan `context-after-compact`.
