# History: crates/farhelm-helm-client

Read before changing or removing a cited rule; nothing here is a current rule.

## Port provenance

- undated (R-FCWQN): the terminal stream's reconnect ladder (0.5 to 15 s, then a probe every 30 s) is the old app's,
  carried over to the desktop app; source: I0079.1

## Decisions

- 2027-01-02 (R-GTBE3) The list and terminal socket connect independently. Either can show a replacement first, so even
  a reconnect has to check which agent sent the replay before giving the view a way to type.

- 2026-12-24 (R-GTBE3): a stop can now take back a message by its prompt ID even before the app learns that it queued.
  The ID survives a reconnect, so the stop still belongs only to the attachment the user acted on. Source is the
  `keep-typed-messages` plan.

- 2026-12-24 (R-FCWQN, R-GTBE3): the maintainer decided that one slow thing must not block what is around it ("Fix
  all"). A directly integrated agent's first message got a terminal's 5 s, so a long conversation could never open over
  a slow connection. The plan chose a wait of 60 s. Progress reports from the helm were the alternative; they need a new
  message between the app and the helm. The cost is that an attach the host accepts and then sends nothing for is
  retried after 60 s instead of 5 s. Source: triage outcome `slow-link-never-opens-long-direct-transcript.md`, plan
  `direct-history-survives-restart`.
- 2026-12-24 (R-FCWQN, R-5JX22): from the same "Fix all" answer, a terminal's first message gets 30 s instead of 5 s. An
  attach waits behind upload data already sent to the host, so on a slow uplink a session could not open while an upload
  ran. The plan reused the watchdog's period, which needs no new setting. A message from the helm that the attach was
  answered was the alternative. The cost is that an attach that was answered and then sends nothing is retried after 30
  s. Source: triage outcome `upload-starves-session-attach-on-slow-uplink.md`, plan `host-commands-do-not-wait`.

## Maintainer-confirmed decisions

- 2026-12-24 (R-BX66A): the maintainer decided that quitting the app removes the temporary file of a configuration
  export still being written, since it may hold saved credentials in the clear. Before, a quit at that moment left the
  hidden file in the folder the user had chosen. The quit path was chosen over a sweep at the next start (R-7NVTN). The
  maintainer approved the rule's new wording the same day. Source: triage outcome
  `quit-leaves-partial-credential-export.md`, plan `config-transfer-is-safe`.

- 2026-12-28 (R-BX66A): the maintainer chose to empty a failed export's temporary file through its handle when it can't
  be removed by name. Until then a folder renamed during the export kept a complete copy, possibly with credentials. The
  leftovers named in the detail were accepted. Source: triage outcome `trailing-moved-export-folder-keeps-copy.md`, plan
  `credential-copy-cleanup`.

## Corrections

- 2026-12-11 (R-NVPBC): the summary now names `other` among the detach codes the desktop app reattaches after; it had
  named only `replaced` and `taken_over`, while the stream's policy and both tests the rule cites already reattached
  after `other`, except a `tab_unavailable` one, which waits for Reconnect (R-2VD3M) and the summary now says so;
  source: found while planning the `acp-slash-commands` plan
