# TODO

A running list of things the maintainer wants fixed or built. This is intent, not history: an entry is REMOVED in the
same PR that addresses it, so the file only ever describes what is still wanted. It is not a roadmap and carries no
priorities unless an entry says so itself.

Sixteen buckets, assigned by the maintainer: "definite simplification" is complexity the maintainer has decided to
remove — the decision is made, only the work remains; "planned" holds accepted work to implement later and suppresses
duplicate review triage within each item's stated scope; "plan decisions to revisit" holds the calls made while a plan
ran or landed, often on the maintainer's behalf when a plan blocked, each recording the alternative; "immediate" is what
should be planned right away, ahead of everything in "near term", and the todo planning flow selects its entries by
default; "plan follow-ups" holds the entries that came out of plans (follow-ups asked for in review, leftovers from
reports and landing notes), kept apart from the rest of the work; "near term" is what should be picked up next after
those; "linux support" holds Linux desktop app installation, packaging, and Linux-specific feature work; "tensorlake"
holds Tensorlake sandbox work, split into "v1" (the first non-experimental release) and "v2" (later); "mid term" is
wanted after the near-term work, sooner than "maybe later"; "doc todo" holds documentation work; "tricky bugs" retains
unresolved bug reports and their investigation findings; "deflake" gathers test and harness reliability work, including
CI execution and restoring gates; "broken tests" records tests that fail deterministically, with the failure and the
evidence that it predates any in-flight work; "code cleanup" holds structural code smells from a whole-codebase
assessment, grouped by kind with a suggested order; "maybe later" is wanted but not soon, and may never happen;
"unbucketized" is everything not yet sorted, which carries no implication either way. Within a bucket, no order unless
the bucket explicitly says so.

Known product fixes stay in their product bucket. "Difficult deflake" retains unresolved failures and their
investigation evidence within "Deflake"; that placement does not establish that the cause is test-only. Move a diagnosed
product fix out of "Deflake" rather than changing user-visible behavior as a test correction.

Only a final ``Plan: `plans/queue/<slug>.md`.`` assigns an entry to a queued plan. Use ``From plan `<slug>`.`` for the
origin of a decision or leftover. The picker still offers those entries. An optional ``Effort: `efforts/<slug>.md`.``
links an entry to its larger effort and goes before any assignment (`efforts/AGENTS.md`).

## Definite simplification

## Planned

## Plan decisions to revisit

## Immediate

- Show a context gauge and percentage beside the prompt in Antigravity (Farhelm) whenever the agent reports usage and
  space permits. Show exact counts on hover. Plan: `plans/queue/direct-agent-usage.md`.

- Keep the reply bullet and age beside the first line of the reply in the Farhelm interface. In 0.48.0-rc.14, progress
  updates between tool calls repeatedly left the bullet and age on an otherwise empty line, with the text two lines
  below. Plan: `plans/queue/direct-agent-reply-spacing.md`.

- **Let Escape always stop a chat-view agent, and make `/clear` refuse instead of discarding.** In the Farhelm
  interface, `/clear` on a busy agent throws away every waiting message and leaves the old conversation open. Make it
  refuse and lose nothing, and make Escape reach idle from every state a user can be in: with a draft typed, a form
  open, a permission request waiting, or a setting change or `/clear` the agent never answered. Say so when the agent
  does not stop. Effort: `efforts/direct-agent-slash-and-clear.md`. Plan: `plans/queue/stop-first-then-clear.md`.

- **Rebuild the chat view's slash menu so that a pick stays a pick.** The menu works out what Enter means from the
  draft's text, the agent's current command list and the last few frames, and its rule needs about 3,400 words of
  exceptions. Record what the draft is (typed text, a picked command, or a message sent before) beside its text, keep
  the rows still while the menu is open, and use one check for Enter, Tab and a click. Effort:
  `efforts/direct-agent-slash-and-clear.md`. Plan: `plans/queue/slash-menu-keeps-the-pick.md`.

- **Add experimental Codex (Farhelm) with the host's existing sign-in.** Follow the
  [implementation sequence](efforts/direct-agent-experience.md#codex-implementation-sequence) through one complete
  conversation. Include steering, explicit queueing, supported decisions, safe refusals, linked child activity,
  interruption, reattachment, clear and Restart. Keep terminal Codex unchanged. Expose the choice only after the launch
  and recovery checks pass. Effort: `efforts/direct-agent-experience.md`. Plan: `plans/queue/direct-agent-codex.md`.

- **Allow ordinary line breaks in multi-line suggested defaults for Antigravity question forms.** In
  `crates/farhelm-supervisor/src/direct_agent/acp/elicitation.rs` (`read_text` and `questions_inconsistent`), allow
  ordinary line breaks in suggested default answers for multi-line plain-text fields (`format: None`), while keeping
  tabs, standalone carriage returns, and other invisible characters rejected everywhere and line breaks rejected on
  single-line formatted fields (dates, emails, URIs). Cover incoming forms, restored checkpoints, tests, and the
  supervisor contract. From plan `direct-agent-antigravity-questions`. Plan: `plans/queue/form-multiline-defaults.md`.

- **Make the three host install, update, and uninstall tests fail loudly instead of silently skipping when `farhelm` is
  not built.** Commit `d827e57d0` (`#6196`) already fixed `debug_farhelm()` in `crates/farhelm-helm/src/provisioning.rs`
  to walk up five ancestors for Rust 1.100+'s test binary layout, but its callers still print `SKIPPED` and return green
  whenever the workspace debug `farhelm` binary has not been built yet. Locate or build the binary automatically (or
  fail loudly when it is missing) so ordinary runs cannot silently pass without exercising host install, update, and
  uninstall. From plan `direct-agent-antigravity-questions`. Plan: `plans/queue/provisioning-tests-need-binary.md`.

- **Dim blocked Antigravity question-form action buttons and explain open approval dialogs.** Open question forms
  (`crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs`) should dim `Submit`, `Decline`, and
  `Cancel question` whenever they cannot act (during the 0.4-second safety pause, when the window is inactive or
  covered, or while an approval dialog is open), brighten them automatically once the 0.4-second pause ends, and show
  "Answer the approval above first" in the footer, hover help, and spoken names while an approval dialog holds them back
  (without displacing validation errors or shifting layout), while keeping option picking, step navigation, typing, and
  Minimize responsive. Share the 0.4-second timing and redraw guard with permission requests so the two copies stop
  drifting apart. From plan `permission-request-blocked-reason`. Plan: `plans/queue/dim-blocked-question-actions.md`.

- **Give file-path click refusals accurate hover-again advice and keep repeat clicks from clearing the explanation
  silently.** Cover download, open, and copy in terminals and conversations: when no preview was open (`Hidden::Absent`
  in `terminal/disclosure.rs`), advise moving the pointer away and hovering again instead of enlarging the window
  (keeping enlarge-window advice only when the preview truly does not fit, and keeping early clicks before a preview
  first appears silent), and preserve refusal explanations on repeat clicks
  (`review_feedback_queue/closed-file-preview-says-enlarge-window.md`,
  `review_feedback_queue/terminal-second-click-refused-file-silent.md`). From plan `link-preview-refusal-advice`. Plan:
  `plans/queue/file-link-refusal-advice.md`.

- **Give the returned-prompt missing-file reminder its own row above the editor.** Whenever returned Antigravity prompts
  lost attachments, show the missing-file re-attach reminder on its own dedicated unclamped row above the editor
  (removing the file hint from the two-line main note) so it is never cut off on narrow panes, keeping the editor and
  permission controls reachable in short windows and accessible to screen readers. From plan
  `returned-prompt-count-first`. Plan: `plans/queue/returned-prompt-missing-file-row.md`.

- **Fix two returned-prompt note-lifetime quirks in the Antigravity prompt view.** Hide the "Up recalls …" hint while an
  open question form replaces the editor (restoring it when the editor returns), and phrase the failed/lost-session
  lost-prompt note in the past tense (such as "The agent couldn't take prompts…") while keeping it visible until the
  next send so it does not contradict a ready editor after Restart. Leave the rare multi-viewer retraction quirk alone.
  From plan `returned-prompt-count-first`. Plan: `plans/queue/returned-prompt-missing-file-row.md`.

- **Stop claiming a failed Antigravity (Farhelm) agent "has ended" in Delete and Replace prompts.** Update the failed
  Antigravity (Farhelm) confirmation wording in `session_list/delete.rs` and `session_list/replace.rs` (for example,
  "The agent failed; deleting discards the session:" and "The agent failed, but replacing still discards any
  conversation the session could resume") so kept sessions with unconfirmed cleanup do not contradict the adjacent error
  message. From plan `failed-create-keeps-session`. Plan: `plans/queue/failed-agent-delete-replace-words.md`.

- **Return launcher focus to a safe non-billing control when a Settings button disappears, and carry the required custom
  agent ID into Add custom agent for Restart with…** Keep both pieces in one plan:
  - When closing Settings removes a focused launcher Settings button (`open_setup` on New sandbox's setup line from
    `sandbox-launcher-polish`, or `open_fix` on a launcher refusal alert from `settings-links-at-control`), send focus
    to a safe non-billing control (such as Open Settings → Recipes in New sandbox, kept visible for that return if
    needed, or an existing safe control like Cancel in Restart with…) instead of Build snapshot or Launch, while leaving
    focus alone if the user moved elsewhere or clicked without focusing the button.
  - Name the exact required custom agent ID everywhere Restart with… explains a deleted custom agent (including the
    greyed Restart menu entry), carry that ID into Add custom agent without marking an untouched form dirty or
    overwriting an existing draft, and keep "Supports session resumption" an explicit user choice while explaining that
    Agent-tab sessions require it (unlike Command-tab sessions).
  - Note: the sandbox/container changed-host-identity wording requested alongside these already landed in `#6416`
    (`88e5b7bc7`). From plan `settings-links-at-control`.

  Plan: `plans/queue/launcher-focus-and-custom-id.md`.

- Keep the five most recently visited Farhelm interface conversations attached, including the open one, so switching
  back to a connected conversation skips transcript replay. Preserve pending work and leave terminal sessions alone.
  Skip benchmarks. Plan: `plans/queue/recent-agent-views.md`.

## Plan follow-ups

- **Keep prompts an Antigravity (Farhelm) agent never got, on the host.** When the agent ends, fails or loses its
  session, the prompts it had not received are lost: those waiting in the host's queue get a warning that quotes only
  their start, and those the app was still sending are at most counted. Have the host keep the full text with the
  session, so that Up brings all of them back after a Restart, also after switching sessions or closing the app. Never
  resend them on their own, don't bring back prompts that were delivered, taken back or discarded by `/clear`, and say
  how many files to attach again. Don't keep the text in the chat view instead: the maintainer rejected that on
  2026-12-23 (`product-council/decisions/2026-12-23-unsent-messages-when-agent-exits.md`). Settle in planning what
  happens to a prompt that never reached the host because the connection was down. Also queued in
  `review_feedback_queue/trailing-closed-run-discards-later-in-flight-prompts.md`. From plan
  `returned-prompt-count-first`. Effort: `efforts/direct-agent-slash-and-clear.md`. Plan:
  `plans/queue/keep-typed-messages.md`.

- **Test live Claude behavior with two `--settings` flags and reconcile custom commands and older sessions.** Run a live
  check against a current Claude binary with two `--settings` flags in both orders (including a deny rule) and record
  the tested version. Update the older internal rule (`R-KRQ5X`) and `hook_refusal` comment with the verified result,
  and decide whether user-written Claude commands (`review_feedback_queue/claude-command-settings-flag-clash.md`) and
  existing stored sessions carrying `--settings` need a warning or fix. Keep the Custom permission flags refusal either
  way. From plan `paste-flags-and-proxy-secrets`. Plan: `plans/queue/claude-settings-flag-clash.md`.

- **Keep the active typing line smoothly in view as an agent-form answer box wraps.** Whenever a growing answer box in
  `direct_agent/view/question_dock.rs` grows from soft wrapping, `Shift+Enter`, or the revealed hidden-character copy
  wrapping above the box, scroll smoothly just far enough to keep the typing cursor visible without fighting manual
  scrolling. Check whether growing text boxes in other scrolling dialogs (such as New session) can share the same
  helper. From plan `approvals-show-hidden-text`. Plan: `plans/queue/question-box-scroll-cursor.md`.

- **Keep a fixed permanent-loss warning visible in bulk Delete for connected sandbox or container sessions.** Above the
  scrolling session list in bulk Delete (`session_list/bulk.rs`), always show a fixed warning summary whenever any
  marked connected sandbox or container session is included—stating that its checkout skips Trash and deleting the last
  session removes the whole environment—and start focus on Cancel whenever permanent non-Trash loss is possible. Keep
  the summary accurate as sessions leave the open question, and coordinate with
  `review_feedback_queue/bulk-delete-question-buries-running-session.md` so running-session and permanent-loss summaries
  share one fixed area. From plan `warnings-name-the-loss`. Plan: `plans/queue/bulk-delete-fixed-warnings.md`.

- **Move keyboard focus to a harmless control when "Keep sessions running" disappears.** When a focused **Keep sessions
  running** button vanishes after lingering turns on — and the user has not already moved focus elsewhere — move
  keyboard focus to a safe, non-launching, non-side-effecting control instead of falling back to the nearest button:
  **More options** on the Agent tab of New session, a harmless non-launching control on the Command tab (not Cancel,
  since a stray Enter discards the draft), and **Refresh** in Settings → Containers (instead of falling onto a leftover
  container's Delete button or the next host's logout-setting button). Fix both places in one small standalone change
  following the same safe-focus rule as the open launcher Settings-button TODO, without waiting for that entry's
  custom-agent work. From plans `warn-sessions-end-at-logout` and `sandbox-setup-recovers`.

- **Keep host setup and automatic Update warnings visible after the host row closes.** Any host setup or automatic
  Update that finishes with a warning — not only a refused logout-survival check — should leave a persistent,
  plain-language warning indicator on the closed host row, flag the host for attention when Hosts is closed, survive
  restarting Farhelm until fixed or dismissed (without nagging on every later Update once dismissed, while remaining
  inspectable in Hosts), and show the administrator's command when the row is opened. Also stop repeating the same
  setup-warning paragraph twice inside an opened host row. Addresses
  `review_feedback_queue/host-setup-warning-hidden-after-success.md`. From plan `warn-sessions-end-at-logout`.

- **Preserve confirmed container-host logout warnings across unreadable checks and bind "Keep sessions running" to the
  shown machine and account.** Once Farhelm confirms a container host will end sessions at logout, an unreadable
  follow-up check must not silently clear the warning — especially after a timeout promising the warning disappears only
  on success — and should tell the user Farhelm could not verify whether the change took effect (while hosts whose
  setting has never been readable stay quiet). Also bind **Keep sessions running** to the specific machine and user
  account whose warning was shown so an unused host entry repointed after the probe cache expires refreshes the warning
  and asks again instead of changing the replacement account silently. From plan `warn-sessions-end-at-logout`.

- **Keep Codex API credentials intact during a sandbox setup rerun after a failed take-over.** When Farhelm clears its
  delivered-credential record before attempting a take-over, keep remembering that Codex credentials were delivered
  there (forgetting only Claude and GitHub delivery stamps, matching how lost replies and post-update sweeps already
  work) so a follow-up setup rerun leaves an existing shared credentials file alone while the next full connection to
  the supervisor still updates or removes both agents' credentials. From plan `removed-credentials-stay-removed`.

- **Decouple API credential failures from GitHub token changes, and warn and retry on failed temporary-copy cleanup
  during sandbox and container credential replacements.** Across sandboxes, containers, and ordinary SSH hosts, a
  failure delivering or removing API credentials — from an undeletable temporary copy, a full disk, or another write
  error — must never stop Farhelm from removing or updating a GitHub token on the same host (and vice versa); attempt
  both while keeping the delivery lock and stopping on a superseded connection, record each success independently,
  report both failures if both fail, and consider per-slot timeout budgets if straightforward. In the same work, when
  replacing a credential file on a sandbox or container (including removing only Claude's or Codex's token while keeping
  the other, or rotating a GitHub token), apply the replacement, warn if an old temporary copy could not be removed, and
  retry cleanup on reconnect to match ordinary SSH hosts (keeping GitHub CLI helper setup out of retry loops if simple).
  From plan `removed-credentials-stay-removed`.

- **Reword the error shown when Farhelm cannot save its pre-take-over cleanup note.** Replace the generic
  credential-delivery storage error on this specific failure (with user-facing wording review) so it says plainly that
  this take-over attempt stopped before contacting the host because Farhelm could not save its local cleanup note, and
  that Retry (or another connection attempt) will go ahead with the take-over using the existing confirmation until
  Farhelm restarts — without claiming an earlier lost-reply attempt never reached the host. From plan
  `removed-credentials-stay-removed`.

- **Run the one-time post-update sweep for leftover temporary credential copies on ordinary SSH hosts.** Give ordinary
  SSH hosts the same one-time check the next time they connect after updating, removing any leftover temporary
  credential copies over the existing supervisor connection without running host setup or changing personal Git or agent
  settings, and retrying on reconnect if cleanup fails. Update the draft release note to drop the SSH-host exception if
  this ships in the same release. From plan `removed-credentials-stay-removed`.

- **Show a persistent note when a reconnect cuts off a stop, setting change, `/clear`, or queued-message take-back.**
  Plan this after `stop-first-then-clear` and `keep-typed-messages` land. Whenever any reconnect — an ordinary network
  drop or an internal reattach — interrupts an unconfirmed stop, model/effort/mode setting change, `/clear`, or Escape
  take-back of a queued follow-up message, check the refreshed session and, if the action did not already take effect,
  show a persistent note outside the rebuilt conversation transcript so the refresh cannot wipe it out: for stop,
  setting change, or `/clear`, say the action may not have gone through (or preserve any definite refusal that arrived);
  for a queued-message take-back, say plainly whether the message is still queued or has already gone to the agent.
  Never retry automatically and never turn an interrupted take-back into a stop for another turn. From plan
  `chat-answers-match-the-screen`.

- **Temporarily narrow the displayed sidebar in narrow windows so the whole session pane fits.** When the window is too
  narrow for the saved sidebar width plus the 320 px session pane, clamp the displayed sidebar width down to its 296 px
  minimum so terminals, chat views, question forms, and permission requests fit inside the window without silent
  horizontal clipping; restore the saved sidebar width automatically when room returns, and start divider dragging and
  keyboard resizing from the displayed width. Keep the existing permission-button visibility check as a backstop, and
  leave the planned Immediate work sharing the 0.4-second lockout pause and redraw guard between permission buttons and
  question forms unchanged. Updates the horizontal-scrolling rule in `CONTRACT/desktop-chrome-and-ui.md` and addresses
  `review_feedback_queue/wide-sidebar-hides-terminal.md`. From plan `chat-answers-match-the-screen`.

- **Refuse plain chat Restart and ended-launch mismatches with both conversation IDs for "Restart with…".** Whenever
  Farhelm saw an unsaved conversation ID on an ended chat agent during catch-up (such as after a failed Delete or a
  disconnect), make plain Restart refuse instead of silently resuming an older saved conversation, naming both the
  unsaved conversation ID and the saved one (if any) so the user can pick in **Restart with…** — and include the unsaved
  ID in the explanation when no conversation was saved and plain Restart is already unavailable. In the same pass, fix
  the ended-previous-launch mismatch refusal (`read_newest_settled_host`) so it honestly explains that the previous
  launch was in a different unsaved conversation and names both IDs for **Restart with…**, reserving "cannot be
  recorded, so it cannot be resumed" for genuinely unrecordable IDs. From plan `failed-restart-keeps-conversation`.

- **Reword refused chat Restart history-read errors to drop "terminal host" and mention Delete when retries keep
  failing.** Across every connection failure while reading an old chat run's history (failing to connect, timing out,
  hitting a read error, or dropping the connection), say plainly that Farhelm lost its connection to (or could not read
  from) the process holding the conversation — never calling it a "terminal host" and never claiming the process ended
  unless Farhelm knows it did (leaving unrelated terminal-session errors to
  `review_feedback_queue/terminal-process-errors-look-like-host.md`). Keep "Try again" first, and add a conditional
  sentence that if retrying keeps failing, the user can try deleting the session — explaining that deleting removes the
  session and the conversation history shown in Farhelm while leaving the agent's own copy on disk intact, without
  promising Delete will succeed, and omitting Delete whenever Farhelm already knows Delete is blocked. From plan
  `failed-restart-keeps-conversation`.

- **Keep reload warnings across subsequent failed Restarts and check consecutive-failed-restart waiting-message cases.**
  Keep warnings carried into or emitted during an interrupted or failed conversation reload below the Restart divider
  across subsequent Restarts until a Restart actually succeeds and opens the conversation, and explicitly preserve and
  test reload warnings both when a reload fails and when the agent exits during a reload (each warning shown once,
  without duplicating partial replay text). Also check the rare cases where a submitted prompt waiting to be sent can go
  unmentioned in a refusal after consecutive failed restarts with an unreachable process. After `keep-typed-messages`
  lands (or fold into it if revised before execution). From plans `direct-history-survives-restart` and
  `failed-restart-keeps-conversation`.

- **Coordinate Tensorlake sandbox snapshot deletion with recipe saves on this helm.** Across every Tensorlake sandbox
  cleanup path (deleting a sandbox host in Hosts, deleting a leftover under Sandboxes not on this helm, and automatic
  cleanup of temporary build sandboxes), coordinate per-snapshot deletion with recipe creation and edits on this helm
  without holding locks across network calls or blocking unrelated saves: if a recipe is saved before deletion claims a
  snapshot, spare that snapshot; if deletion has already claimed it (including while a delete request is in flight or
  timed out with an uncertain outcome), refuse the save with an explanation and keep the user's edits intact. From plan
  `deletes-spare-what-you-use`.

- **Skip reading recipes when a Tensorlake sandbox has no snapshots and narrow stored-recipe reads.** Before reading
  saved recipes during Tensorlake sandbox cleanup, check Tensorlake's snapshot list and skip recipe reads whenever the
  sandbox has no snapshots. Across all callers that inspect saved Tensorlake recipes, read only the columns each
  operation needs — recipe names only when recognizing build sandboxes or starting sessions, and recipe settings rather
  than past build records when checking snapshot bases — while continuing to refuse deleting actual snapshots and
  keeping the host listed whenever a sandbox has snapshots and any recipe's settings cannot be read (do not guess by
  scanning raw unreadable text for snapshot IDs). From plan `deletes-spare-what-you-use`.

- **Spare recipe-base snapshots during automatic cleanup of temporary Tensorlake build sandboxes.** Give automatic
  cleanup of temporary Tensorlake build and preparation sandboxes the same rule as deleting any other Tensorlake
  sandbox: spare any snapshot that a recipe on this helm uses as its base, while continuing to refuse recipes based
  directly on snapshots Farhelm itself built and manages as build outputs. From plan `deletes-spare-what-you-use`.

- **Run a one-off live Tensorlake check on named images and manual snapshots.** Using throwaway resources on a real
  Tensorlake account, test (1) whether deleting a snapshot breaks creating a fresh sandbox from a named image registered
  from that snapshot (or causes Tensorlake to refuse deleting the snapshot), and (2) whether manually taken snapshots
  still report their source sandbox after the sandbox stops. Open a code follow-up only if the check confirms a real
  breakage, refusal, or discrepancy. From plan `deletes-spare-what-you-use`.

- **Say "a recipe on this helm" in every Tensorlake sandbox delete confirmation and pre-creation note.** Add "on this
  helm" to the remaining Tensorlake sandbox delete confirmations (deleting a sandbox host, deleting the last session in
  a sandbox, and bulk deletion) and to the note shown before creating a new Tensorlake sandbox, matching the phrasing
  already used under Sandboxes not on this helm. Do this directly without waiting for
  `review_feedback_queue/delete-question-hides-other-computers-sandbox.md`. From plan `deletes-spare-what-you-use`.

- **Keep the currently open session read on screen while Farhelm records its new output.** Treat new output on the
  currently open session as read locally as soon as the automatic read mark is dispatched (synchronously on the store
  push before redraw) until the helm confirms or refuses it, so the open session never briefly flips to unread and its
  sidebar menu stays open alongside a steady unread dot and header status line. Keep the helm authoritative if recording
  fails, and keep an explicit **Mark unread** sticking until the user leaves and returns or new output arrives. From
  plan `menus-act-on-what-you-chose`.

- **Ignore unmodified Escape and Enter briefly after any menu closes by itself.** Whenever an auto-closing menu
  (session, group, marked-session, right-click context, or host menu, on both Mac and Linux) closes on its own and
  returns keyboard focus to a session, ignore unmodified Escape and Enter presses for half a second unless another key
  or click happens first. From plan `menus-act-on-what-you-chose`.

- **Keep a reopened waiting launch form's pending confirmation visible while another launch is busy.** When reopening a
  waiting launch form that already holds a pending confirmation (running without permission checks or creating a billed
  sandbox) while another launch is starting, keep the confirmation visible so the user can see why the first launch
  stopped, disable its launch-starting buttons with the same wait message as the Launch button (keeping Cancel active),
  and re-enable them once the busy launch ends so one click starts the session — never queuing consent to run
  automatically later. From plan `menus-act-on-what-you-chose`.

- **Name the original session in "Replace session" and "Restart session" forms and the shared waiting notice.** Make
  **Replace session** and **Restart session** forms — and the shared waiting notice that reopens waiting launch forms —
  clearly name the original session they will replace or restart so multiple waiting forms cannot be confused. Addresses
  `review_feedback_queue/restart-with-form-names-no-session.md` and coordinates with
  `review_feedback_queue/launch-notice-calls-question-a-failure.md`. From plan `menus-act-on-what-you-chose`.

- **Mention disabled container templates and cleared recent container setups in Adopt warnings.** Update the shared
  Adopt warning wording used in both the Adopt menu help text and host-mismatch notices so hosts that can run containers
  (SSH hosts and this computer, not sandboxes or containers) unconditionally state that accepting a new machine also
  disables any container templates using that host and clears its recent container setups. Note related open queue items
  `review_feedback_queue/adopt-breaks-templates-and-recents.md` and
  `review_feedback_queue/adopt-drops-sessions-without-asking.md` when planning. From plan
  `trust-stays-with-its-machine`.

- **Show "on an unavailable host" and real container host names in template summaries.** Everywhere a container
  template's destination phrase appears (the template list, quick launch picker, and new-session launcher), display an
  unavailable or removed container host plainly as "on an unavailable host" instead of "on host 0", and pass the current
  host list into template summaries so working container hosts show their actual names instead of internal host numbers.
  Addresses `review_feedback_queue/container-template-summary-shows-host-number.md`. From plan
  `trust-stays-with-its-machine`.

- **Scope short Tailscale host names to your own tailnet and guide unmatched-name fixes.** Resolve short Tailscale host
  names only to machines belonging to your own tailnet, requiring the full Tailscale name or Tailscale IP for machines
  shared from another tailnet and explaining that requirement (showing the full name to enter where available) when a
  short name matches only a shared machine, without adding an opt-in or confirmation prompt. Alongside this, add careful
  replacement-name guidance to unmatched Tailscale host refusals: explain where to find Tailscale's assigned name or IP
  and surface candidate machines reporting the old name for the user to verify, without ever connecting automatically.
  From plan `trust-stays-with-its-machine`.

- **Disable container templates when settings import strips a self-matching host's identity.** When importing a settings
  bundle strips a remote container host entry's recorded Farhelm installation identity because that entry matched this
  computer, disable container templates pointing at that stripped entry (matching how import already strips that entry's
  permissions, saved credentials, and tunnels). Leave container templates enabled for imported hosts that never had a
  recorded identity, such as container hosts without Farhelm installed or hosts never connected before export. From plan
  `trust-stays-with-its-machine`.

- **Disable container templates when a container host without Farhelm changes machine or user account.** On a container
  host over SSH without Farhelm installed, when Farhelm detects a different Linux machine or user account at that
  address while no containers or images remain there, disable that host's container templates and clear its recent
  container setups (written durably at FULL sync, bumping the feed), matching Adopt. From plan
  `trust-stays-with-its-machine`.

- **Reword the OMP post-restore notification when the conversation reporter cannot be verified.** Whenever Farhelm has
  no verification record for the conversation reporter an OMP session started with (such as after restoring an older
  backup or an unrecorded launch), state plainly that Farhelm cannot verify the session's conversation reporter and can
  no longer follow conversation switches instead of blaming an older version — keeping the existing Restart and
  **Replace with…** guidance and reserving the older-version wording for when Farhelm actually sees an older reporter.
  From plan `restored-backup-keeps-newer-work`.

- **Narrow unreadable past-launches folder failures, recover automatically, ask before Restart stops a working recovered
  chat agent, and tighten the two weak safety tests.** When a host's past-launches folder is unreadable at startup, keep
  reachable running agents working normally instead of turning every session on the host unknown, keep ended or
  unanswered sessions unknown only while the folder stays unreadable, and recheck the folder automatically after startup
  so unknown sessions recover without a manual service restart. Always check live working status inside direct-agent
  Restart before stopping a recovered, previously unknown chat agent and ask first if it is actively working. In the
  same follow-up, tighten the two weak safety tests added in `#6182` (`assert_shows_unread_launch` in
  `crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs` and its refusal sibling) so they verify Stop and
  Restart refusals too (not just Delete) and confirm the intended refusal step actually ran. From plan
  `restored-backup-keeps-newer-work`.

- **Write launch and tab records durably, clear pre-reboot damage automatically, and add a warned force-delete override
  for stuck sessions.** Ship prevention first: write terminal, direct-agent, session, and terminal-tab launch records
  durably (with file and directory fsync) before starting their shells so power loss cannot leave a damaged file behind,
  scope launch records to the host boot so startup clears pre-reboot damage automatically after a reboot when nothing
  from before the reboot can still be running, and explain clearly what is wrong and how to recover for any remaining
  same-boot refusal instead of telling the user to try again
  (`review_feedback_queue/power-loss-makes-session-undeletable.md`). Also add an explicit in-app force-delete override
  for sessions stuck with a damaged record after a clear warning that an untracked shell may keep running — cleaning up
  everything Farhelm can safely identify via scopes and session/tab markers without guessing unidentified processes, and
  sharing the warn-and-confirm override mechanism with other wedged sessions that currently refuse deletion (such as
  `review_feedback_queue/hung-exited-chat-session-undeletable.md`). From plans `restored-backup-keeps-newer-work` and
  `tab-closes-ask-and-report`.

- **Reuse verified post-restore chat agents at startup instead of probing twice and keeping stale status.** When startup
  discovers a newer directly integrated chat agent after a restored backup, pass that already-verified host straight
  through instead of discarding it and probing the same socket a second time, drop the backup's old status immediately,
  show the session as unknown until the newer agent reports its status, and retry the connection automatically without
  requiring a service restart. From plan `restored-backup-keeps-newer-work`.

- **Advance each Restart's launch number past any surviving launch files on disk.** When Restart starts a new run of a
  session, choose a launch number higher than the highest number used by any surviving launch file left on disk for that
  session (not only `.host` files), without modifying the session's current run or status beforehand. Keep sequential
  launch numbers rather than switching to random identifiers so upgrade-compatible recovery ordering stays intact. From
  plan `restored-backup-keeps-newer-work`.

- **Return keyboard focus safely to the underlying dialog when a focused approval card disappears.** Plan this after
  `screen-readers-reach-controls` lands. Whenever a focused control on an approval card disappears over an open dialog —
  whether focus arrived via a screen reader or a future keyboard shortcut, and whether the user answered the card, the
  request expired, or another request replaced it — return keyboard focus to the dialog's prior control (or its safe
  default answer if that control is gone or destructive) instead of falling back to whichever button sits closest on
  screen. Handle the underlying dialog closing first cleanly, and test all four cases against a real destructive
  confirmation dialog. From plan `card-presses-hit-their-target`.

- **Let a confirmed Delete of an ended session end a known-process frozen terminal tab directly.** When a confirmed
  Delete covers open tabs, the session's agent is confirmed ended, and Farhelm knows which running program holds a
  frozen shell tab's connection (preserving the tab-vs-agent distinction in recorded launch files so Delete can use the
  same verified socket-peer evidence the restart-then-delete workaround already uses), end that tab and delete the
  session directly instead of refusing after a supervisor restart. Keep refusing with honest wording (dropping "Check
  the session and try again") when the program is unknown, the tab's stored details are damaged, or the session's agent
  record itself is unreadable. On 2026-12-25 the maintainer adopted the council's reserved recommendation for this
  change (`product-council/decisions/2026-12-25-deletes-finish-or-say-why-review.md`, Q1), revising the 2026-12-24
  ruling to keep refusing Delete after a supervisor restart. Settle
  `review_feedback_queue/failed-chat-delete-ends-unreadable-tab.md` in the same plan so failed-chat Delete and
  ended-session Delete share one consistent rule. From plan `deletes-finish-or-say-why`.

- **Report late failures and unconfirmed outcomes of Stop, Restart, Rename, and session creation in the Notifications
  bell.** Whenever Stop, Restart, Rename, or session creation (including Clone and **Restart with…**; consider folding
  in terminal-tab open/close, which shares the same 20-second wait) fails after the 20-second reply bound or cannot be
  confirmed because the connection dropped, post an entry in the Notifications bell naming the action, host, intended
  session, and reason, and distinguishing a known failure from an unconfirmed outcome. Update their 20-second timeout
  messages to point to Notifications and retire stale "still being carried out" lines on the session once settled.
  Addresses `review_feedback_queue/late-restart-launch-failure-only-logged.md` and
  `review_feedback_queue/timed-out-action-line-never-settles.md`. From plan `deletes-finish-or-say-why`.

- **Persist every left-behind checkout notice from Delete and Replace in the Notifications bell.** Save every "checkout
  was not archived" notice from Delete and Replace in the Notifications bell — whether the reply was timely, late, or
  requested by an agent — with the host, leftover folder path, and reason, while keeping the inline session-list banner
  for immediate visibility and avoiding duplicate entries for the same outcome. Dismissing the inline banner must never
  delete the saved bell copy (mark the matching bell entry read instead so it stays in history without re-alerting).
  Addresses `review_feedback_queue/delete-notice-band-drops-left-behind-paths.md`. From plan
  `deletes-finish-or-say-why`.

- **Post a Notifications bell notice when an approved background sandbox or container launch fails with no waiting
  requester.** Whenever an approved agent-requested sandbox or container launch fails in the background, no requester is
  still waiting for the answer (because the asking session was deleted or replaced, its request connection dropped, or
  the 30-minute wait expired), and cleanup cleanly removed the environment so no failed host entry remains in Hosts,
  post a notice in the Notifications bell naming the recipe, launch destination, failure reason, and that the
  environment was removed. Keep failed-cleanup environments listed in Hosts as today. From plan
  `deletes-finish-or-say-why`.

- **Record and display the real move error in Checkout Trash when background removal setup fails.** When Delete moves a
  discarded checkout into Checkout Trash inside a kept sandbox or container and the immediate move aside for background
  removal fails, record and display the actual failure reason in Checkout Trash and in any trash notice generated for
  the Notifications bell instead of the generic "background removal is unavailable" text, updating that reason if a
  later Retry fails. From plan `deletes-finish-or-say-why`.

- **Show the 20-second "Delete is still running" notice on slow sandbox and container session Deletes.** Stop discarding
  the 20-second "still running; Notifications will say why" reply for slow sandbox and container session Deletes
  (including bulk deletion) so the session row and header keep showing a neutral in-progress notice until the session
  leaves the list, its host reads as being deleted, or another action starts, rather than snapping back to looking
  normal and usable. Addresses `review_feedback_queue/slow-environment-session-delete-goes-quiet.md`. From plan
  `deletes-finish-or-say-why`.

- **Report late failures of deleting a whole sandbox or whole container in Notifications or Hosts.** When deleting a
  whole sandbox or container (from a session Delete or from Hosts) fails after the 20-second reply bound before the
  environment is sealed, surface the failure in the Notifications bell or on the host row in Hosts instead of returning
  the host to looking ordinary with the reason only in logs, and update the specs that currently accept that log-only
  gap. Addresses `review_feedback_queue/late-whole-environment-delete-failure-only-logged.md`. From plan
  `deletes-finish-or-say-why`.

- **Let Close end a verified unresponsive or frozen shell tab directly.** When a live shell tab stops answering and its
  contact loss is lasting, **Close** currently refuses even when Farhelm still holds the verified terminal-host process
  identity. Let **Close** end an unresponsive or frozen shell tab directly whenever Farhelm can verify which running
  program belongs to it, using the same process-identity and cleanup safety checks **Delete** already uses so it never
  stops an unrelated process and the user does not have to delete a whole session with a working agent just to clear one
  tab. Keep refusing when the terminal cannot be verified. Pairs with the ended-session Delete frozen-tab follow-up.
  From plans `deletes-finish-or-say-why` and `tab-closes-ask-and-report`.

- **Spell out hidden and direction-changing characters in New session's name field.** Match Clone, Replace with, New
  session's folder field, and the template editor so invisible and direction-changing characters are spelled out while
  editing New session's session name field while leaving an unedited name's original characters intact. Check whether
  New session's conversation ID field should do the same unless there is a deliberate reason to keep it raw. From plan
  `folders-stay-with-their-machine`.

- **Keep Approvals ticked in Save as template across a same-default agent switch.** When the user chooses a safe
  approvals level (such as Guarded) and switches to another agent that shares that same default and keeps it selected on
  screen, keep Approvals ticked in Save as template instead of dropping the record of that choice. Keep passive defaults
  unticked, clear the tick when switching agents changes the displayed level, and never carry an agent's built-in YOLO
  default across agents. Decide during planning whether levels restored from Clone or Restart with should also keep the
  tick across a same-default switch or only hand-clicked choices should. From plan `folders-stay-with-their-machine`.

- **Refuse saving a mismatched host and folder in Save as template after a machine change.** Apply the same
  machine-change check as Launch when opening Save as template from a form whose folder belongs to a previous machine
  (for example after a failed launch left the form open while the host was replaced), preventing the replacement host
  and old folder from being saved together until the user re-chooses the host or folder or unticks one of them. Keep an
  already-open Save as template panel anchored to the machine identity and folder it captured when it opened. From plan
  `folders-stay-with-their-machine`.

- **Refuse downgrading a stopped host during Setup.** Give both Add host and rerunning a failed setup the same
  installed-version downgrade check on a stopped host that Update already performs: if a stopped host already has a
  newer Farhelm installed, change nothing, name both versions, and tell the user to update Farhelm on this computer
  first. Keep stopped-host owner checks out of Setup, matching Update and `R-QPEP8` (which already accepts that gap).
  Closes `review_feedback_queue/setup-rerun-downgrades-silent-host.md`. From plan `host-updates-land-safely`.

- **Add the Mac restart step to both manual-removal error messages.** Update both Mac manual-removal refusals—when an
  installation is too old to update and when the command-line uninstaller cannot safely lock Farhelm's files—to explain
  that Farhelm's background service keeps running after you quit the app and tell Mac users to restart their Mac (with
  reopening windows turned off, and without reopening Farhelm until removal is finished) before moving the app to the
  Trash. Share just that short Mac restart sentence between both messages while keeping the rest of each message
  tailored to its situation (keeping the restart step in the manual-removal fallback of the "too old" message and
  keeping the wording `scripts/test-install-sh.sh` checks). From plan `host-updates-land-safely`.

- **Keep raw SSH and remote host error text out of automatic-update local logs.** When an automatic host update fails
  during pre-update checks, stop writing raw error text printed by SSH or the remote host into Farhelm's local log. Log
  only safe details—which host, which step failed, and a safe failure category such as a timeout or exit status—while
  keeping full error details visible in the app when you run Update yourself or check the host in Hosts. From plan
  `host-updates-land-safely`.

- **Ignore ordinary remote shell startup banners and explain remaining startup noise cleanly.** Ignore ordinary text
  printed by a remote host's shell startup files across host setup, updates, container-runtime checks, and ongoing
  session connections (for example by printing a per-invocation start marker before Farhelm's command and skipping a
  bounded prefix of stdout without changing the binary wire protocol). When startup output still breaks communication,
  strip Farhelm's own internal control text from the error, never misreport a supported OS as unsupported, quote a short
  excerpt of what the host printed, and advise silencing startup output for non-interactive SSH commands. If handling
  ongoing session connections proves unexpectedly involved, ship the clearer errors first rather than holding everything
  back. Closes `review_feedback_queue/host-setup-probe-hides-hello-error.md`,
  `review_feedback_queue/startup-file-output-gives-protocol-error.md`, and
  `review_feedback_queue/shell-greeting-reported-as-not-linux.md`. From plan `host-updates-land-safely`.

- **Clear the failed-uninstall automatic-update pause on Adopt.** When you choose Adopt to accept a replacement machine
  at a host's address, clear any automatic-update pause left behind by a failed uninstall on the previous machine. Keep
  the pause in place if Farhelm merely discovers the old installation is still running. From plan
  `host-updates-land-safely`.

- **Refresh host connection state immediately when Update discovers an identity change.** When a user-started Update
  refuses because the host's machine identity changed, immediately refresh Farhelm's host connection state so Adopt
  appears in the host's menu right away instead of waiting for the next background probe or Retry. Consider doing the
  same immediate refresh when a user-started Update or Setup discovers another Farhelm owns the host and advises Take
  over. Apply only to user-started runs so background automatic updates do not disturb a working connection, and keep
  Adopt confirming the replacement identity through the host connection itself. From plan `host-updates-land-safely`.

- **Surface failed host uninstalls outside the Hosts panel.** When an uninstall that already started fails while Hosts
  is closed, show a visible warning or notice leading back to that host's row instead of letting "Uninstalling" vanish
  silently from the sidebar. Decide at the same time what an uninstall whose outcome is unknown should show. Closes
  `review_feedback_queue/failed-uninstall-reported-only-in-hosts.md`. From plan `host-updates-land-safely`.

- **Fix dangling colons and incomplete consequence wording in bulk confirmation rows and two titleless prompts.**
  Rewrite bulk Restart/Replace, Delete, and Stop confirmation rows together so every row is a complete sentence stating
  what happens to that session—with no dangling colons (such as "Delete anyway:" or "Restarting resumes the
  conversation:") and no nested questions (such as "Stop this session?")—using one shared way of writing bulk
  consequence statements so future bulk dialogs do not copy the bug while keeping the underlying running-agent and
  open-tab checks shared. Fix the same trailing colon on the two single-session prompts that omit a trailing title:
  Restart in the top bar and Replace on the interrupted session card. Closes
  `review_feedback_queue/bulk-delete-rows-end-mid-sentence.md` and resolves the dangling-colon part of
  `review_feedback_queue/restart-question-omits-what-stays.md` (close or narrow that entry depending on whether the
  extra Restart context is included). From plan `always-ask-before-hidden-loss`.

- **Keep selection marks on sessions skipped while waiting their turn in bulk Restart/Replace.** When a session changes
  while waiting behind earlier sessions in a confirmed bulk Restart/Replace and Farhelm skips it with a "Try again"
  note, keep its selection mark—matching sessions that change while the confirmation dialog is open and matching bulk
  Stop's waiting skips—while preserving selection changes made while the batch runs. Align `R-Q4DVY`'s detail text with
  its summary ("Skipped rows keep their marks"). Leave failed-row mark clearing to
  `review_feedback_queue/failed-bulk-rows-lose-their-marks.md`. From plan `always-ask-before-hidden-loss`.

- **Ask before closing a newly shown shell tab right after the previous shell tab exited on its own.** On both Mac and
  Linux, even when Skip session confirmations is turned on, ask once before closing the newly revealed shell tab when
  the previous shell tab disappeared on its own (for example after typing `exit`) and the close-tab shortcut is the very
  next input, while keeping consecutive closes fast when you closed the previous tab through Farhelm's own close
  shortcut or close button. Update Settings help to describe that distinction, and coordinate with
  `review_feedback_queue/key-after-shell-exit-hits-next-terminal.md`. From plan `always-ask-before-hidden-loss`.

- **Isolate Grok's version check on Restart from login-shell background output.** Capture Grok's version-check output on
  its own channel after login-shell startup finishes so background programs started by the login shell cannot mix stray
  text into it and cause repeated false Grok 2.x refusals on Restart. Keep the strict version parser, size bound,
  exit-status check, and existing timeouts rather than loose regex matching or caching the shell environment. From plan
  `restart-finds-the-conversation`.

- **Add a Copy conversation ID button to the dropped-Claude-conversation bell notification.** Carry the dropped
  conversation ID explicitly on the session notification and render a keyboard-accessible **Copy conversation ID**
  button in the bell list so you do not have to transcribe a 36-character ID before opening Restart with… closes the
  bell. Consider giving the bell's leftover-Podman warning the same copy control for its container IDs
  (`review_feedback_queue/podman-warning-ids-cannot-be-copied.md`). From plan `restart-finds-the-conversation`.

- **Refuse an ordinary Restart while Farhelm is still retrying a failed read of a newer conversation.** When you press
  ordinary Restart (without picking a specific conversation under Restart with…), refuse before stopping the agent if
  Farhelm is still retrying a failed read of a newer conversation report for that session, instead of quietly stopping
  the new conversation and resuming an older saved one. Scope the refusal to failed-read retries within their bounded
  retry window so an un-timed waiting report cannot block Restart indefinitely. From plan
  `restart-finds-the-conversation`.

- **Stop Settings and session-bar microphone menus from auto-continuing an idle kept recording.** Choosing a microphone
  in Settings or the session bar should only save your preferred microphone (and switch an already-live recording). Only
  the kept recording bar's own **Mic** button or **Continue** should start recording again on an idle kept recording.
  Update the product rule and test that currently expect Settings to restart an interrupted recording. From plan
  `keep-dictated-speech`.

- **Ignore the second click of a double-click on kept-recording controls and distinguish Dismiss from Discard.** Ignore
  the second click of a double-click (`first_click_only(true)`) on **Discard**, **Send**, and **Continue** in the kept
  recording bar and on **Discard** and **Send** in kept-recording window notices so another recording sliding into the
  same spot is never deleted or sent by accident, while keeping a single deliberate Discard immediate. Also rename
  **Dismiss** on kept-recording window notices (for example to **Hide notice**) and visually separate it from
  **Discard** so hiding a notice is not confused with permanently deleting speech. From plan `keep-dictated-speech`.

- **Warn clearly when a kept dictation recording may be missing audio.** Reword the recovery message on the kept
  recording bar and window notice for recordings recovered after closing without a clean stop so it warns plainly that
  the ending may be missing (without attempting to write a new marker to a full disk). Also warn while actively
  dictating if saving audio to disk fails, and remember that save failure even if disk space frees up before a normal
  stop so an ordinary stop reason (such as switching sessions) cannot hide that part of the recording was not saved.
  From plan `keep-dictated-speech`.

- **Finish pending local dictation deletions on ordinary Quit.** Make deliberate Discard and completed dictation
  delivery survive an immediate ordinary Quit so a just-discarded or just-sent recording does not reappear as unsent on
  next start. Remove audio samples before metadata, ensure queued background writes cannot recreate a deleted recording,
  and settle pending local deletions during ordinary Quit without waiting on unfinished network uploads or noticeably
  delaying Quit. From plan `keep-dictated-speech`.

- **Make Cancel and Escape while continuing a kept recording drop only newly added audio.** When you click **Continue**
  on a kept recording and then press **Cancel** or **Escape**, drop only the audio added since **Continue** and return
  to the kept recording instead of deleting the entire recording. Keep **Discard** on the kept bar deleting the whole
  recording, and keep **Cancel** and **Escape** during a first, uninterrupted recording discarding all of it. On
  2026-12-25 the maintainer adopted the council's reserved recommendation for this change, revising the earlier approved
  plan rule (`R-2P4J5` / `keep-dictated-speech`). From plan `keep-dictated-speech`.

- **Verify rewritten Mac microphone capture live on a real Mac before the next release.** Run a live dictation pass on
  real Mac hardware covering dictating and listening to delivered audio end to end, switching sessions and returning
  before sending, quitting and reopening with a kept recording, and disconnecting a microphone mid-sentence before
  continuing on another, and fix anything found. From plan `keep-dictated-speech`.

- **Fix two failed-start launch-helper cleanup gaps for chat sessions.** Handle both in one small follow-up:
  - On a failed Restart of a chat-interface agent (especially on a Mac), when the launch helper disappears before
    reporting which agent process it started, warn and treat cleanup as unconfirmed instead of reporting cleanup
    finished, matching failed new-session launches and reconciling `R-KQHJK`.
  - On a failed new-session launch, once Farhelm has verified a launch helper belongs to that failed launch, keep its
    verified identity and still signal it to stop if the follow-up check freezes, while keeping the session listed with
    its unconfirmed-cleanup warning (leaving failed Restart's hung-helper handling unchanged). From plan
    `direct-history-survives-restart`.

- **Make Reconnect now visibly unavailable while a reconnect attempt is underway.** Keep the 60-second reconnect wait,
  and show **Reconnect now** on the reconnect card as visibly unavailable (explaining why, preserving keyboard focus,
  and avoiding awkward flicker on quick attempts) while an attempt is already underway, enabling it again during
  scheduled retry waits, across both chat and terminal sessions. From plan `direct-history-survives-restart`.

- **Explain unfinished suspended sandboxes in New session, include silent setup exit codes, and tighten the no-record
  retry test.** Handle three small Tensorlake sandbox setup follow-ups together:
  - In New session, when you select a suspended sandbox whose setup never finished, explain that its setup is unfinished
    and point you to Hosts to resume it and run setup again (without waking the sandbox or starting charges) instead of
    showing "Choose a connected host before launching".
  - When a remote Tensorlake sandbox setup command (initial connection check or preparation step) exits with an error
    without printing anything, include its exit status or signal in the error while preserving any output the sandbox
    did print.
  - Tighten `an_unfinished_sandbox_is_asked_about_only_with_a_record_of_it` so its `"no create"` retry check actually
    waits for the retry to finish and re-asserts that Farhelm never contacted Tensorlake with the saved API key. From
    plan `sandbox-setup-recovers`.

- **Clean up private export and import working copies on ordinary Quit.** Track active configuration export, import, and
  import-inspection working directories in Farhelm's private data folder and remove them on ordinary Quit (matching how
  partial export files in the chosen folder are cleaned up on quit, so temporary copies holding credentials are never
  left behind), and add a test verifying that the real quit handler invokes that cleanup. From plan
  `config-transfer-is-safe`.

- **Keep refusing configuration imports across failed Retry attempts after a local identity conflict.** Once Farhelm has
  observed this machine's local host report a changed or duplicate identity, keep refusing configuration imports across
  failed **Retry** attempts until this machine's local host connects again or the conflict is resolved, while still
  allowing imports during an ordinary offline outage with no known identity conflict. From plan
  `config-transfer-is-safe`.

- **Fix the error message when copying a remote file's contents to the clipboard is cut short.** When copying a file's
  contents from a remote host fails partway through after transfer begins, report that the file could not be read to the
  end, note that the host may have disconnected, and tell the user to try again—leaving the clipboard unchanged and
  keeping the helm-connection error when reaching the local helm itself fails. Closes
  `review_feedback_queue/cut-short-copy-blames-helm.md`. From plan `config-transfer-is-safe`.

- **Keep export outcomes inside the Export card and block every Settings close route over an unseen export failure.** In
  Settings → Export & import, place export progress and results inside the Export card (and import's inside the Import
  card) and scroll them into view when they change. Mark Export & import in the Settings list on an unseen export
  failure (treating an error hidden behind the unsaved-changes prompt or scrolled out of view as unseen), and make every
  route out of Settings—Close, Discard, and Save—reveal an unseen export failure before closing while applying Save or
  Discard to other Settings edits independently. Closes `review_feedback_queue/export-result-below-fold.md`. From plan
  `config-transfer-is-safe`.

- **Cancel chat permission requests with blank choice labels or missing, empty, or duplicate answer IDs.** Cancel any
  permission request in the chat interface whose answer choices include a missing, empty, or whitespace-only label, or a
  missing, empty, or duplicate agent answer identifier, explaining why. Apply the same check when restoring saved
  permission requests after an update (cancelling the unusable request while leaving the rest of the conversation open).
  From plan `direct-approvals-show-the-action`.

- **Recognize damaged chat permission and form requests even when their ID follows the body.** Recognize damaged
  permission requests and form questions by their request type even when their identifying number appears after the
  damaged body, giving them the uncapped unreadable-message warning and letting one press of **Interrupt** end the
  affected turn in Farhelm without waiting for the agent, while leaving ordinary damaged updates unchanged. Consider
  also treating trailing non-whitespace bytes after a complete ordinary update on the same line as a damaged message.
  From plan `direct-approvals-show-the-action`.

- **Refuse chat Restart or Restart with… when the agent returns an explicit unreadable conversation ID.** Keep allowing
  an agent to omit its conversation identifier on resume/load (assuming it stayed on the requested conversation), but
  refuse the start when the agent returns an explicit non-text value instead of quietly treating it as omitted. From
  plan `direct-approvals-show-the-action`.

- **Run a two-turn live Antigravity check before the next release.** With maintainer opt-in (uses paid model quota), run
  the existing two-turn live Antigravity check once before release—start a session, send a first turn, press Restart,
  and send a second turn to confirm it continues the same conversation under the tightened protocol-version and
  conversation-ID checks. From plan `direct-approvals-show-the-action`.

- **Skip automatic container startup and refuse Suspend and Resume while a container is marked for deletion.** Whenever
  a container is marked for deletion (whether deletion is in progress or failed, including after a Farhelm restart),
  skip automatic startup—rechecking right before starting under the host lock so an already-scheduled start cannot slip
  through—and refuse Suspend and Resume while marked for deletion. Keep Retry available and keep background status
  checks running as today. From plan `containers-leave-nothing-behind`.

- **Drop misleading "use Resume" advice when a newly created container exits on launch.** When a newly created container
  is not running on launch (and Farhelm immediately deletes it), report only its observed state (such as exiting before
  becoming ready) alongside any specific reason Podman gave, without telling the user to use Resume. Keep Resume advice
  when launching runs into an already-existing container from an earlier attempt that Farhelm keeps instead of deleting.
  From plan `containers-leave-nothing-behind`.

- **Report incomplete preparation instead of "Not built" after an interrupted container recipe build.** Fix the recipe's
  host status line in both Settings → Recipes and the new-session launcher so an interrupted build whose software image
  already exists (built but preparation never finished) reports incomplete preparation instead of "Not built; builds on
  first launch", never contradicting build timestamps or edit notices, while keeping the rebuild notice when you edit
  the recipe. Closes `review_feedback_queue/interrupted-container-build-says-not-built.md`. From plan
  `containers-leave-nothing-behind`.

- **Narrow menu and header safety checks so unrelated background updates do not silently drop clicks.** Across host
  menus, host action prompts, session menus, and the buttons at the top of an open session, narrow the press-safety
  comparison from the entire host or session state to the fields that affect the control's target, wording,
  availability, confirmation, or consequences so background updates (such as connection-attempt counts or session
  activity updates) stop silently dropping clicks. From plan `containers-leave-nothing-behind`.

- **Point Forget this host to Host settings, tighten the late-Podman-reply test, and drop internal host numbers from
  busy errors.** Handle three small container-host follow-ups together:
  - Add a sentence inside **Forget this host** pointing to changing the host's address in **Host settings** if the
    machine only moved, whenever Farhelm recorded the machine's identity from an earlier connection and can verify a new
    address.
  - Tighten `a_podman_check_in_flight_is_withdrawn_with_the_host` so it actually releases the stalled Podman reply after
    Forget and proves the late reply is dropped.
  - Replace internal host-number wording ("host 2 is busy") with "This host is busy" (closing
    `review_feedback_queue/busy-host-refusals-use-internal-number.md`). From plan `containers-leave-nothing-behind`.

- **Verify new and changed container-host flows against a real disposable remote container host before the next stable
  release.** Using a real disposable remote host with real OpenSSH and Podman, check Forget this host, changing a
  container host's address (including a real SSH sign-in and a refused attempt to point to a different machine),
  Uninstall refusal (confirming the host installation stays intact), automatically starting a stopped container while
  its host's Farhelm service is disconnected, and failed container starts—checking Farhelm across restarts and what
  remains on the remote host, plus running the existing localhost-SSH real-Podman test—and file code follow-ups with
  regression tests only for anything that fails. From plan `containers-leave-nothing-behind`.

- **Use the reserve-and-replace fallback for Mac downloads to drives with companion download-mark files.** When a Mac's
  Downloads folder sits on a network drive that supports hard links while storing macOS's download mark in a separate
  companion file, Farhelm currently downloads the whole file and then refuses to save it because hard-linking leaves the
  companion file behind. Route those drives straight to the existing reserve-and-replace fallback used for exFAT and FAT
  drives, remove the fragile trial-link probe, and treat I/O errors when checking for a companion file as errors rather
  than silently bypassing the check. Note the caveats: this extends the brief empty-file overwrite window between
  reserving the name and replacing it to shared network drives (only a program overwriting that exact name without
  checking can lose a file, and a crash at that instant can leave an empty file), and whether AppleDouble companion
  files keep the download mark across rename on SMB/NFS has not been verified on a real Mac; keep refusing if the mark
  does not hold. From plan `files-arrive-whole`.

- **Add a neutral top-banner style for successful background downloads.** Successful background downloads (including
  downloads that saved and opened cleanly) currently use the red alert top-banner style, training users to ignore real
  alerts. Add one reusable neutral (non-error) top-banner style with readable text and buttons in both themes for
  successful completion notices, while keeping failures, refusals, and downloads that saved but failed to open in the
  existing red alert style. Leave other top banners alone. From plan `files-arrive-whole`.

- **Show a compact active-downloads list with progress, Cancel, and unseen finished results.** Downloads now continue
  after switching sessions or closing a tab, leaving no way to see whether a transfer is progressing or hung, or to
  cancel it from another session. Add one compact, keyboard-accessible list of active downloads reachable from any
  session or tab — showing each file's name, source session, progress (bytes received, plus total size when known), and
  a Cancel button — staying out of the way when nothing needs attention. Also retain unseen finished and failed download
  results in the list (including final numbered filenames and which file failed) until seen
  (`review_feedback_queue/download-result-fades-unseen.md`; council majority 2–1, with the minority alternative of
  keeping the list strictly to active downloads and pausing the five-second in-session fade until the window is active).
  From plan `files-arrive-whole`.

- **Deliver the host's real refusal reason when a large upload fails before or partway through transfer.** When a large
  upload is refused early or mid-stream (for example because the host's disk fills up), dropping the unread request body
  closes the local loopback connection while the client is still writing, turning the host's refusal and "not uploaded"
  outcome into a misleading lost-connection or "couldn't confirm" message
  (`review_feedback_queue/refused-large-upload-hides-reason.md`). Fix the client/helm transfer path so early and
  mid-stream refusals reliably deliver the host's actual reason and not-uploaded outcome for uploads of any size. From
  plan `files-arrive-whole`.

- **Add a Copy button for shown-only uploaded paths and a Dismiss control for the attachment strip.** When Farhelm shows
  an uploaded file's remote path in the strip floating over a terminal instead of typing it in (such as while an agent
  waits on a question or after a terminal program ends), the strip has no Copy button, its text cannot be selected
  (dragging selects terminal text underneath), later uploads replace earlier paths, and nothing dismisses it. In one
  coordinated change, add a keyboard-accessible Copy button on shown-only uploaded paths and a Dismiss control for
  messages in that strip, keep shown-only paths visible across later uploads and session switches until dismissed, and
  keep drag-to-select working on the terminal underneath (`review_feedback_queue/uploaded-path-cannot-be-copied.md`,
  `review_feedback_queue/attachment-failure-line-cannot-be-dismissed.md`). From plan `files-arrive-whole`.

- **Fix the mixed dropped-folder message so it does not claim nothing was uploaded.** Dropping ordinary files alongside
  a folder uploads the files while skipping the folder, yet the error strip falsely says nothing was uploaded
  (`review_feedback_queue/dropped-folder-says-nothing-uploaded.md`). Reword the message when files were also dropped so
  it speaks only of the skipped folder. From plan `files-arrive-whole`.

- **Report when switching sessions or losing a host cancels a file-contents copy.** Copying a remote file's contents to
  the clipboard is currently dropped silently if you switch sessions or the host becomes unreachable mid-read, leaving
  stale clipboard contents with no word (`review_feedback_queue/session-switch-drops-contents-copy-silently.md`). Post a
  clear notice naming the file instead of failing silently, without letting a late copy overwrite newer clipboard text.
  From plan `files-arrive-whole`.

- **Let ordinary file uploads finish across session switches.** Downloads and dictated voice recordings now survive
  switching sessions, while ordinary file uploads are still cancelled on switch
  (`review_feedback_queue/session-switch-cancels-running-upload.md`). Let ordinary file uploads finish in the background
  across session switches, keeping the uploaded path (or the attached file in chat sessions) waiting when you return
  without typing into an unattended terminal — or fall back to a clearer cancellation notice if background uploads turn
  out unexpectedly costly. From plan `files-arrive-whole`.

- **Apply one save-time validation standard across the desktop template editor and agent template commands.** Update
  agent template create and edit commands to refuse any setting the template's agent type does not offer (model, effort,
  approvals, and initial prompt) before showing an approval card, naming the incompatible fields and adding explicit
  options so an agent can clear leftover fields deliberately on edit rather than silently dropping user choices
  (`review_feedback_queue/agent-template-saved-with-unoffered-choices.md`). In the same change, apply three missing
  save-time checks across both the desktop editor (including Save as template) and agent template commands: refuse a
  built-in catalog model known to belong exclusively to another agent, refuse a model ID containing spaces (trimming
  outer whitespace), and refuse a folder path that is neither absolute nor under `~`, explaining how to fix each
  (`review_feedback_queue/template-keeps-other-agents-model.md`,
  `review_feedback_queue/template-saves-model-with-space.md`,
  `review_feedback_queue/template-saves-relative-folder.md`). Keep partial templates without an agent type, unknown
  well-formed custom model IDs, and repair, export, import, and Delete with Undo of already-stored templates working.
  From plan `template-editor-refuses-bad-values`.

- **Improve shortened file edits in the chat view: room sharing, omitted-part counts, around-difference excerpts, and
  real pre-cut totals.** Fix the remaining rough edges in how the chat view trims and summarizes large edit tool calls
  in one coordinated follow-up (`review_feedback_queue/cut-diff-shows-untouched-lines-changed.md`; triage
  `review_feedback_queue/distant-edits-drawn-as-rewrite.md` first so diff line-counting and trimming are not reworked
  twice):
  - Distribute a tool call's size budget dynamically across its parts regardless of order so longer edits borrow unused
    room from shorter ones, and let pure insertions, pure deletions, and new files use the unused room from the empty
    other side.
  - Visibly report how many parts of a tool call were omitted past the 64-part cap even before expanding (saying "parts"
    unless distinct file counts are known).
  - When an overlong changed line still exceeds its room, show aligned before-and-after excerpts around the first
    difference (marking omitted beginnings and endings) rather than only matching prefixes.
  - Send and show real pre-cut `+/−` totals on the tool call's header row (including edits omitted past 64) alongside a
    visible shortened cue everywhere counts appear — folded row, 12-line preview, copied summaries, and screen readers —
    hiding the counts rather than showing them unqualified in narrow panes where the cue does not fit. Place the
    truncation note directly under each shortened file when expanded instead of once after the last file, and mark
    already-saved edits carrying the existing truncation note (or calls without full totals) as partial. Keep tool
    approval prompts separate and complete. From plan `direct-transcript-reads-right`.

- **Recognize tilde code fences (`~~~`) in chat replies.** Render and copy code blocks fenced with three or more tildes
  verbatim like backtick fences, requiring the matching fence character (and at least as many characters) to close and
  keeping the single-line rule so a line like `~~~cargo test~~~` stays visible as literal text
  (`review_feedback_queue/one-line-code-fence-hides-reply-text.md`). Do not add 4-space indented code blocks or run a
  wider Markdown audit. From plan `direct-transcript-reads-right`.

- **Report overtaken turns truthfully in the chat view instead of showing `Worked for ...`.** Have the supervisor
  preserve and report when a newer prompt overtook an open turn instead of emitting a normal finish. An overtaken turn
  keeps a neutral work summary (such as `3 reads · 1 command`) with no `Worked for ...` completion time, keeps tools
  still running from that earlier turn shown as active rather than labeled `unfinished`, and updates those tool rows in
  place as results arrive, including across reconnects. From plan `direct-transcript-reads-right`.

- **Keep keyboard focus across waiting approval cards and add a global shortcut to reach them.** When working on an
  approval card from the keyboard and it closes while another waiting request opens in its place, keep keyboard focus on
  a harmless control on the new card (such as Copy ID or a focusable card heading where Enter approves nothing) instead
  of dropping focus back into the terminal or a shell tab; never steal focus from someone typing in a terminal or
  answering with the mouse, and return focus once the queue is empty. In the same follow-up, add a dedicated window-wide
  keyboard shortcut that focuses the waiting approval card on that harmless control from anywhere in the window —
  including a terminal or an open dialog — without closing the dialog or losing drafts
  (`review_feedback_queue/no-shortcut-reaches-approval-cards.md`). Show the shortcut on the card and in Keyboard
  shortcuts, keep Tab and Shift+Tab navigating inside the card while focused over a dialog, let Escape return focus to
  where you came from without answering, and protect any SSH tunnel consent warning raised above the cards so the
  shortcut cannot activate controls behind it. Confirm the cross-platform key chord during planning. From plan
  `approval-cards-tell-everything`.

- **Require a YOLO answer on new resume-only templates and fix template stacking in both directions.** Require agents
  creating a new launch template with a nonblank resume command to state explicitly whether it bypasses safety checks
  (matching template edits). Also fix template stacking across New session (making the GUI apply the combined safety
  result rather than individual template fields), CLI and agent `--template` stacking, and older partial templates: a
  partial template supplying a start or resume command without a safety answer must not inherit an earlier template's
  "not YOLO" label, and a "not YOLO" resume-only (or launch-only) template must not erase an earlier template's YOLO
  warning for a command that remains. From plan `approval-cards-tell-everything`.

- **Fix the Restart approval heading for fresh-start sessions and auto-clear stale Add host refusal lines.** Update the
  Restart approval card heading and its label in the waiting-requests list whenever a fresh conversation is possible
  (such as Claude sessions) so it does not unconditionally promise to resume while the details below warn it may start a
  new conversation. In the same small follow-up, automatically clear stale Add host refusal lines ("close the other
  dialog first" and "wait for the host change to finish") as soon as the blocking dialog closes or the host change ends,
  matching how the tunnel warning line clears (`review_feedback_queue/add-host-refusal-line-stays-stale.md`). From plan
  `approval-cards-tell-everything`.

- **Make Replace ask on permanently lost status even with confirmations skipped, and name sandboxes/containers in bulk
  Delete.** Make both single-session Replace everywhere and bulk Restart/Replace (whenever any marked session would be
  replaced) ask before acting on a session whose status Farhelm has permanently lost, even when **Skip session
  confirmations** is turned on, and update that setting's help text to match Delete. In the same small follow-up, update
  the bulk Delete confirmation title, confirm button, and disabled-button hover help on the marked bar while sandboxes
  or containers are being deleted to name sandboxes, containers, or sandboxes and containers specifically based on what
  the action will destroy outright (using singular or plural as appropriate, wrapping cleanly in small windows, and
  updating if a session drops out while the dialog is open). From plan `bulk-actions-cover-what-you-see`.

- **Hold the sidebar header height steady during a Shift-drag.** Keep the header area above the session list at its
  pre-drag height throughout a Shift-drag so adding sandbox or container buttons does not wrap the bar and push rows
  downward under the pointer: if no sessions were marked beforehand, show only the live marked count in the sidebar
  heading's existing height; if sessions were already marked, keep the visible bar as drawn and update only its count so
  it neither grows nor shrinks mid-drag. Show the full wrapping marked-sessions action bar only after releasing the
  mouse button, keep the exact selection last highlighted on screen, keep updating the highlighted range on scroll or
  list changes, and retire the anti-flicker freeze workaround and its accepted gap. From plan
  `bulk-actions-cover-what-you-see`.

- **Fix unreachable-tab, recovery-card, and failed-close wording across Close, Stop, and tab tooltips.** Combine the
  tab-close wording cleanups into one pass (which can land without waiting for Close's behavioral change):
  - For unreachable tabs where Farhelm cannot verify the terminal, advise waiting a moment and trying again when loss of
    contact may pass (`Unavailability::may_pass`, noting Farhelm keeps trying to reconnect), reserving session-delete
    advice for lasting failures while warning that deleting the session ends the agent too
    (`review_feedback_queue/unreadable-tab-close-advises-session-delete.md`).
  - Check whether the session actually offers **Restart** (covering plain shells, custom commands, and non-resumable
    agents) before advising Restart, never advise deleting an ended non-restartable session "while it's running", apply
    the same corrected advice to Stop's failed tab-close summary, and advise using a newer version of Farhelm when the
    tab was started by a newer version.
  - Update the main-tab hover tooltip in both the tab strip and all-tabs menu across all three session types (regular
    agent, experimental agent, plain shell) so whenever the recovery card stands in its place, hovering describes the
    recovery view rather than a missing terminal without promising Restart (and check the disabled **New terminal**
    tooltip beside a non-restartable session's recovery card).
  - Replace raw 36-character internal tab IDs and "reaped" jargon in failed-close messages, Stop failure summaries, and
    sticky window notices with the tab's familiar name, plain language, and a clear statement of whether Farhelm keeps
    retrying cleanup automatically or whether you need to close the tab again
    (`review_feedback_queue/failed-tab-close-names-internal-id.md`). From plan `tab-closes-ask-and-report`.

- **Give shell tabs stable lifetime numbers and guard open close questions against renumbering.** Assign each shell tab
  a stable number for its lifetime (surviving restarts) so closing an earlier tab never shifts later tabs' numbers and
  human tab names in sticky notices stay unambiguous (`review_feedback_queue/shell-tabs-renumber-when-one-closes.md`).
  If stable numbering lands separately, immediately withdraw any open close question whose tab's displayed number
  changes in the interim so confirming "Close Terminal 2?" can never end the shell now labeled Terminal 1
  (`review_feedback_queue/close-question-names-renumbered-tab.md`). From plan `tab-closes-ask-and-report`.

- **Show the red permission-escalation banner whenever a template resets permissions to a riskier agent default.**
  Revisit the permission-escalation rule across template application so any net move from a safer permission mode to a
  riskier one through an agent's default — including a single reset template without an agent switch — shows the red
  warning banner with **Undo** and a clear reason explaining that a template reset permissions to that agent's default.
  Suppress the red banner only when a template names the final permission mode explicitly. From plan
  `templates-apply-what-they-show`.

- **Compute the launcher's changed-settings notice from the net before-and-after form.** Instead of keeping leftover
  notices from intermediate agent switches, compute the changed-settings notice from the net difference between the form
  before templates are applied and the final form after. Explain each real net change (including cleared model or effort
  settings lost during a round trip) accurately for the final agent, and omit the permission line when the red banner
  already explains the permission change. From plan `templates-apply-what-they-show`.

- **Switch to auto-numbering when a template supplies a numbered base name matching an existing exact name.** Whenever a
  template changes a checkout name from a typed exact name or a fixed, non-numbered template name to an auto-numbered
  base name, include the auto-numbered state in the preview check and switch into auto-numbering so an existing
  name-taken conflict advances straight to a free numbered name (such as `docs-2`) even when the text did not change.
  Keep the current number when reapplying the same already-numbered base. From plan `templates-apply-what-they-show`.

- **Make template renames a single atomic operation on the helm.** Replace the client's multi-step template rename
  sequence and half-saved retry state with one atomic helm rename that writes the new name, moves its quick-launch mark
  and number shortcut, and removes the old name in one transaction — or leaves everything unchanged on failure (refusing
  to overwrite another existing template) while keeping the editor's changes ready to retry. That prevents stranded
  duplicates from third-name saves, closed editors, and dropped connections, and eliminates the incomplete delete-step
  error. If the helm change has to wait, apply a one-sentence interim wording fix on the delete step telling the user
  that the new name was saved, giving the removal error, and noting that pressing **Save** again in the open editor
  retries finishing the rename (without claiming the old template is still present). From plan
  `templates-apply-what-they-show`.

- **Run existing process-tracking and cleanup unit tests in automated macOS CI checks.** Add `farhelm-supervisor`'s
  existing `procs::` and `service::sweep::` unit tests to the automated macOS checks in `.github/dist-build-setup.yml`
  and `.github/workflows/ci.yml` (`uninstall-macos`), updating `.agents/validation.md` and `.agents/run-all-tests.md` in
  the same change, so future changes to Mac process tracking are tested automatically without building privileged
  multi-user CI infrastructure. From plan `agents-start-behind-wrappers`.

- **Check Linux `sudo` Delete order and close the terminal first only when another user's process blocks the scope.**
  Verify on a Linux systemd host whether a `sudo`-wrapped agent keeps a session's systemd scope alive until its terminal
  closes. If it does, have Delete close the session's terminal first only when another user's process (`OutOfReach`) is
  confirmed as the reason the session group stayed alive (never when the user manager cannot answer or process
  inspection failed), then re-verify that both the surviving process and the session group are gone before deciding
  whether Delete succeeded or failed — naming the surviving process and how to end it if it still remains. If Linux
  already stops such sessions cleanly, change nothing. From plan `agents-start-behind-wrappers`.

- **Preserve unconfirmed Podman container-stop warnings whenever Delete fails.** Whenever Delete fails after stopping a
  session's processes — whether because of a surviving `sudo` program, a terminal that would not close, or another
  teardown failure — preserve and report any unconfirmed Podman container-stop warning alongside the failure, including
  the container details and instructions for checking it (matching Stop, Restart, and tab close), since a later Delete
  retry cannot rediscover the container once the first attempt ended `conmon`. From plan `agents-start-behind-wrappers`.

- **Use each agent's own identifier field name in validation errors.** Draw each agent's identifier field name —
  "session ID" for both Goose and OpenCode, "session file path" for Pi and OMP, and "conversation ID" for the remaining
  agents — from one shared source so validation errors match the field labels across **Restart with…**, new sessions,
  and the command line. From plan `agents-start-behind-wrappers`.

- **End post-resize activity suppression immediately on user keyboard or paste input.** Record terminal resizes when
  `terminal.resize()` runs (on attach and resize) and clear the post-resize activity ignore window immediately whenever
  real keyboard or paste input is sent to the session (ignoring clicks, mouse movements, and focus events), so a command
  typed right after opening or resizing an idle shell or screen-watched agent counts right away even if input arrives
  before the next screen check. Keep the passive two-check settle window unchanged for resize-only redraws, and drop the
  workaround typing loop from `scripts/gui-e2e-smoke.py`. From plan `status-follows-the-agent`.

- **Preserve age and read state and suppress turn-finished sounds when restarting ended sessions.** Fix both Antigravity
  (Farhelm) and terminal sessions together so restarting an ended session and reloading its old conversation preserves
  its previous activity age and read state and does not play a spurious turn-finished chime, while a prompt supplied at
  launch, typed right away, or genuine new work and questions still count immediately
  (`review_feedback_queue/restart-startup-marks-session-unread.md`). From plan `status-follows-the-agent`.

- **Keep the last recorded work timestamp when an Antigravity (Farhelm) agent dies while its host service is away.**
  When an Antigravity (Farhelm) agent dies mid-turn while its host's Farhelm service is away, stop dating its activity
  to "just now" when the service returns; keep the timestamp of its last recorded work while continuing to show the exit
  status and any explanation (unlike finished-while-away work, ended rows never show an unread dot). From plan
  `status-follows-the-agent`.

- **Replace "agent host" wording in Antigravity (Farhelm) refusals and warnings.** Across **Stop**, **Restart**,
  **Replace**, **Delete**, bulk **Restart**, and neighboring user-visible Antigravity messages
  (`review_feedback_queue/agent-host-wording-blames-machine.md`), replace "agent host" with wording about the session's
  agent process or Farhelm not being able to tell whether the agent is running, so users are not sent to check their
  machine connection. Keep clear statements of what did not happen, when to retry, and any specific recovery advice.
  From plan `status-follows-the-agent`.

- **Update an Antigravity (Farhelm) session's activity time when a newly sent prompt starts a turn.** Date an
  immediately dispatched Antigravity (Farhelm) turn as soon as the prompt starts the turn (not when merely queued behind
  an active turn) so a newly running session does not sit at the top of the list showing an old age for up to a minute.
  Coordinate with `review_feedback_queue/quick-answer-never-marked-unread.md` (fixing it first or in the same change) so
  answers finishing within a minute of that turn-start timestamp do not miss their unread dot. From plan
  `status-follows-the-agent`.

- **Delete declined ready checkouts in the background right after falling back.** When a launch declines a ready
  checkout (for example because a Git hook touched a file changed by incoming commits) or fails to update it from GitHub
  before handing files to the session, hand that copy to the existing post-launch background cleanup (renaming it into
  the private trash namespace before returning) so it is deleted promptly without slowing the launch, instead of piling
  up until the host service restarts. Test concurrent launches and a failed ordinary clone, and if this lands before
  release update `releasing/changelog.d/spare-files-in-the-way.md`. From plan `checkout-spares-never-block`.

- **Run the 30-day cached-clone cleanup periodically and disclose and manage the shared repository cache.** Run the
  30-day age sweep of unused ready checkouts and unused shared repository caches periodically on each host (roughly once
  a day, coordinated with the ready-checkout worker and skipping busy repositories and active claims) rather than only
  at service startup. Disclose both cached copies in Settings, discard ready checkouts promptly when **Keep a checkout
  ready for faster launches** is turned off, and let users clear a host's cached repositories from Settings
  (`review_feedback_queue/hidden-repository-cache-never-disclosed.md`). Do not let immediate switch-off propagation
  delay the daily sweep and accurate help if notifying hosts right away proves complex; update the help text in the
  meantime if the full follow-up waits. From plan `checkout-spares-never-block`.

- **Keep running shared repository cache maintenance when ready-checkout preparation fails.** Whenever preparing or
  updating a ready checkout fails for any reason (including restricted Linux containers blocking filesystem checks,
  unexpected folders, or interactive GitHub credential prompts), log the failure and still run background maintenance on
  the shared repository cache (`git gc --auto`), reusing the existing cache-only maintenance pass. From plan
  `checkout-spares-never-block`.

## Near term

- **Let an agent create a host with "Start YOLO sessions without asking" already on.** Support agents being able to
  create a host with the YOLO allow setting turned on immediately on creation. This does not bypass the approval shown
  to the user for the creation. It only lets that approval and that creation have the YOLO flag set from day one.
  Circumstances that prompted this: an agent was asked to add four new worker hosts and start a Claude Code session in
  YOLO mode, with a fresh checkout of the Farhelm repository, on each. It added the first host (Farhelm accepted it
  through the host-add dialog, installed it, and the agent waited for it to connect), then tried to create the session.
  Farhelm refused the YOLO launch and started nothing: the new host "asks before YOLO launches, so an agent may not
  start a YOLO launch … To let agents do this, turn on 'Start YOLO sessions without asking' in [the host]'s settings".
  The agent noted this is a per-host setting it cannot override, so it had to stop and ask the user to turn the setting
  on for that host and then tell it to retry, and to do the same for each of the other three hosts once added, or it
  would hit the same refusal on each. Its only other option was guarded mode (Claude's auto mode), which it can start
  without the setting, but the user had asked for YOLO and the existing executors run that way, so it waited.

- **Review the two-lane desktop channel before moving more commands.** Check how the shared queue limit, per-lane
  watchdog and operation keys interact, and verify the boundaries in `Work::lane()`. Connecting N hosts and opening
  Checkout Trash can send up to 2N reads in quick succession. Revisit the choice to wait for the pushed epoch after a
  delete times out. If a post-delete read reports that removal is finished, another read is pending when the old delete
  reply arrives, and that pending read fails, the can shows removal that already ended for one more recheck interval
  (three seconds). If the first refresh fails before the delete reply arrives, Trash may show the read failure without
  showing the accepted removal.

- **Prepare the new conversation of an Antigravity (Farhelm) `/clear` in the background.** Today the old conversation is
  given up as soon as the agent names a new one, before its permission mode, model and effort are set, so a `/clear`
  that goes wrong halfway can leave a session that only Restart gets out of. Set up the new conversation beside the live
  one, switch when it is ready, and drop it when anything fails. Plan this after experimental Codex (Farhelm), which
  needs the same thing. First check on a real agent that one process keeps two conversations apart, permission mode
  included. Effort: `efforts/direct-agent-slash-and-clear.md`.

- **Make the main agent tab closeable like any other terminal tab.** Allow closing the main agent tab on its own while
  keeping the session and any open shell tabs alive, with Restart/Replace recreating the agent tab and its only special
  status being that it always sits left-most when present. Deferred from `terminal-tab-shortcuts` because it spans the
  protocol, supervisor, helm, desktop UI, and product spec and needs decisions on two design tensions: Replace currently
  deletes the session (killing all shell tabs) while Restart is only available for resumable conversations, and closing
  the last tab needs clear session-deletion vs. recovery-card semantics (including managed checkouts and disposable
  sandboxes).

- **A slow host still delays ordered desktop actions.** The desktop app keeps live updates flowing during host waits.
  Session Stop and Delete, environment Suspend, Resume, Stop and suspend, Delete and Retry-delete, Checkout Trash
  listing and deletion, host checks, Updates and Uninstalls, the sandbox and container lists in Settings with their
  Deletes, and the Tensorlake key Test now run independently of ordered commands. Credential replacement is the next
  candidate. It waits at most 20 seconds total for delivery across hosts, with up to four deliveries in parallel. The
  remaining ordered work is launcher reads and Launch, session Rename, Restart, Replace, tabs and tunnels, the other
  host management, including Delete sandbox or container from the Hosts panel, the list's sort order and the saves in
  Settings. Review the two-lane channel and the operation boundaries before converting more of them. From plan
  `slow-host-async-actions`.

- **Run the desktop app's own supervisor as the same launchd job remote Macs get.** Asked for by the maintainer on
  2026-11-08 while planning remote macOS hosts: once that plan has landed and remote Macs are validated as stable, move
  the local Mac's supervisor from being started detached by the desktop app to the same per-user launchd job, so every
  Mac uses one consistent mechanism. Related: "Let the Mac's supervisor outlive the desktop app" under Maybe later.

- **Reconsider how desktop app settings are stored (consider a separate SQLite database).** Right now, desktop-app-level
  settings outside the helm live in JSON files (`desktop-client.json`, `desktop-window.json`) largely for historical
  reasons rather than a deliberate design choice. Reassess moving desktop-app-level settings into a dedicated SQLite
  database of their own — keeping it separate from `helm.db` so settings that logically belong only to the desktop app
  (such as automatic updates and window state) are not forced into the helm's database — and decide whether any of them
  should later participate in configuration export and import.

- **Improve cross-version schema compatibility for configuration export and import.** The initial `config-export-import`
  plan guarantees imports only between the exact same Farhelm version (cross-version imports warn of undefined behavior
  and run `apply_schema` on a temporary copy if the user clicks through). Making cross-version export and import
  genuinely supported is non-trivial for three main reasons:
  - Exported `helm.db` copies are scrubbed (identity and runtime tables such as `registry_namespace`,
    `helm_creation_build`, and `session_cache` are empty, and `Local.host_identity` is `NULL`), whereas `apply_schema`
    migrations are written and tested against live `helm.db` files. Promising older-to-newer upgrades requires keeping
    every future migration scrubbed-bundle-safe and maintaining historical scrubbed-bundle fixtures to test migrations
    against.
  - Semantic drift inside JSON columns (`launch_templates.fields_json`, `tensorlake_recipes.spec_json`,
    `custom_agents.spec_json`, `ntfy_alerts.config`, `hosts.credentials_json`) can silently misread or drop settings
    across two Farhelm releases that share the same `SCHEMA_VERSION`, without triggering any SQLite migration error.
  - SQLite `apply_schema` upgrades are one-way, so importing a bundle from a newer Farhelm into an older one is never
    supported by schema migration alone and would require an explicit interchange format or forward-compatible
    versioning if downgrades are ever wanted.

- **Handle links split across lines inside box-drawn table cells.** When a URL in the terminal wraps across lines inside
  a bordered table cell (breaking mid-URL before a vertical column separator and continuing on the next line of the
  cell), hovering only highlights and previews the split portion on that line, and clicking it misses the rest of the
  link and opens the wrong or an invalid location.
  - Findings from 2026-12-19 investigation: screenshot inspection showed Farhelm's OSC 8 destination preview panel (bold
    host plus target, no mismatch warning) with the target URI itself already truncated right at the column border
    (`.../permali` on row 2 while `nk/<id>/)` continued un-underlined on row 3). On that build, Farhelm only opened that
    preview panel for OSC 8 program hyperlinks (and Mac remote-localhost tunnel hints), never for plain printed external
    URLs—which proves the program inside the terminal wrapped the cell first and emitted an OSC 8 hyperlink with an
    already-truncated target.
  - Live capture of Codex 0.179.0 via `scripts/agent-tui.py` showed Codex draws borderless `━━━` tables (no vertical `│`
    column borders) and emits the full target URI on both wrapped rows of a table cell, so the broken box-drawn table
    was not Codex—it was likely Claude Code or another box-table TUI.
  - Next step: test Claude Code via `scripts/agent-tui.py` (with maintainer go-ahead for its folder-trust prompt in a
    scratch directory) on a Markdown table containing a wrapped URL, capturing raw PTY output to confirm whether Claude
    Code emits truncated OSC 8 targets (for an upstream bug report rather than overriding explicit OSC 8 targets in
    Farhelm under `R-0E2HJ`). Separately decide whether plain printed (non-OSC 8) URLs wrapped across box-drawn table
    cells also warrant multi-row reconstruction. Printed URLs already stop at box-drawing and block characters.

## Linux support

- **Tunnels from remote sessions on Linux.** The desktop app opens Cmd/Ctrl-click tunnels (and approval cards' Tunnel
  and open) only in the Mac app; on Linux the pill, the consent switch and the card's Tunnel and open are not offered.
  Port them to the Linux desktop app: the tunnel consent switch in Settings → Terminal, Ctrl-click to tunnel a loopback
  link, the tunnel pill, and the approval card's Tunnel and open, with the same consent and refusal rules as the Mac.

- **Linux installation and updates for the desktop app.** The GPUI desktop app runs on Linux but has no install story:
  no package (tarball, .deb, AppImage or Flatpak not chosen), no desktop entry or icon install beyond what a build
  provides, and no auto-update (the updater runs only in the installed Mac app, so Linux shows no update UI). Decide the
  package form and architectures, how updates arrive (a self-updater, the package manager, or manual), and write the
  install docs and SPEC "Installation and updates"' Linux sentences to match. Known Linux issues to settle with it:
  - No desktop entry or icon is installed, so there is no menu launcher. The app id the entry must match is
    `org.scode.farhelm.desktop`, the Mac bundle id, reused on Linux until decided otherwise. A second launch brings the
    open window forward by forwarding its `XDG_ACTIVATION_TOKEN`, so the launcher must pass one for the compositor to
    allow focus.
  - A launch without a Wayland display refuses with a line on stderr only (Linux has no native alert on that path), so a
    launch from a desktop menu in an X11-only session shows nothing. X11 is not supported at all.
  - No updater and no update UI on Linux: the updater runs only in the installed Mac bundle.
  - The local supervisor is started detached and outlives the app, as on the Mac; whether an installed Linux app should
    run it some other way (a systemd user unit, say) is open. SPEC "Topology"'s Linux NOTE says how the Linux app runs
    and keeps its local supervisor is not specified yet; it needs replacing once this is decided.
  - Under KDE (KWin draws the title bar) the app is untested: no drawn bar, no GPUI Kit frame margin, the 722 by 596
    minimum, and drag, resize and close by KWin's own bar.
  - In a real GNOME session the drawn title bar's drag, double-click maximize and Minimize are untested (headless Mutter
    has no pointer drag and no visible minimize), and a close the compositor asks for (Alt+F4) reaches the app by
    another path than the drawn Close button, also untested.

- **Select-all key for Linux text fields.** Since the emacs-text-field-keys plan, Ctrl+A in a Linux text field moves to
  the start of the line, as on macOS, so Linux text fields have no select-all key (no Edit menu, and fields have no
  context menu). Decide how and whether to have one.

## Tensorlake

### v1

- **Investigate Tensorlake's ssh gateway leaving forwarded channels open, and report it if it is a bug.** Through the
  gateway, an ssh client holding a remote-forwarded connection never learned that the sandbox side was gone: the sandbox
  side was torn down within half a second, but the local ssh and its connection to the local service were still up 185
  seconds later, with keep-alives on or off, while an ordinary OpenSSH server ended the same setup in about 1.3 seconds
  and the gateway did end a connection with no forwarded channel open. Confirm what the gateway does (including whether
  it relays a forwarded channel's close in the ordinary case where only the sandbox-side client hangs up), and if it is
  a gateway bug, send Tensorlake a report with the minimal reproduction. Everything known so far, measured and inferred
  kept apart, is in `lore/2026-11-07-tensorlake-gateway-forwarded-channels.md`.

### v2

- **Agent-requested Tensorlake hosts.** Let an agent request a host by naming an existing recipe, behind the user's
  approval.

- **Live resize of Tensorlake hosts.** A host is created at its recipe's size, and a recipe's size change affects only
  hosts created afterwards. Tensorlake can resize a running sandbox in place (CAS image format only): it takes one to
  two seconds and keeps processes running; CPUs go up and down, but memory never shrinks below what the sandbox booted
  with, so a sandbox meant to flex has to boot small. Let the user resize a Tensorlake host (or apply its recipe's
  current size) without recreating it. Phase 1 left this out deliberately.

- **Live resize for sandbox sessions.** Let a session's sandbox boot small and grow on demand, preserving its running
  processes. Build on "Live resize of Tensorlake hosts" above; expose it from the session's controls. The first version
  launches at the recipe's size and offers no resize control.

- **Per-repository warm snapshots for sandbox sessions.** Build on a recipe's prepared snapshot, then refresh each
  checkout with an incremental `git fetch` when a session starts. Decide how these snapshots are refreshed. Keep using
  the recipe's GitHub token delivery to each sandbox for private repositories. Design records:
  `lore/2026-11-03-tensorlake-sandbox-hosts-design.md` ("Phase 2, as far as it was thought through", plus the measured
  platform facts) and `lore/2026-09-29-per-session-sandboxes-as-the-remote-host-goal.md`.

- **Possibly: shared scratch volumes for sandbox sessions.** Explore Tensorlake cloud volumes as scratch space shared by
  sandbox sessions.

- **Possibly: fork a warm sandbox session.** Explore a memory checkpoint or live copy that preserves running processes.
  A copied supervisor retains its identity and the sandbox's boot ID, so an independent fork needs an explicit answer to
  that ownership problem. Ordinary Clone starts a fresh sandbox from the recipe instead.

## Mid term

- **Migrate Antigravity (ACP) system instructions to standard ACP `systemPrompt` once Antigravity supports it.** Gated
  on Antigravity advertising standard `sessionCapabilities.systemPrompt` append support. Keep sending
  `_meta.antigravity.systemPrompt.append` until then so instruction delivery never breaks; once Antigravity supports the
  standard top-level `systemPrompt` append field, prefer it over the undocumented `_meta` key (and drop the `_meta`
  fallback once all supported CLI versions advertise standard support). From plan `antigravity-acp-interface-audit`.

- **Show an Antigravity (ACP) turn held only by background commands as idle.** Once the
  `antigravity-acp-mid-turn-prompts` plan lands, prompts reach Antigravity while a background command holds its turn
  open, but the session still shows the turn as working and Running, and no turn-finished sound or alert fires, until
  every such command exits. The maintainer accepted that gap for the plan and asked for this entry (2026-12-10). Probed
  against live `agy acp` 1.5.30 and checked against T3 Code (`pingdotgg/t3code`, MIT, clean-room architectural review)
  on 2026-12-13, and **deferred for now** to wait for ACP v2 (`state_update` + `background` list; see the Mid term entry
  "Adopt ACP v2's prompt lifecycle and background work once harnesses ship it"):
  - What already works: persistent daemons (`run_command` with `IsDaemon: true`) already return `stopReason: "end_turn"`
    immediately in `agy acp` 1.5.30 (~48 ms after `usage_update`, well before the daemon exits), so they already go Idle
    without holding the turn open. `IsDaemon` is therefore not a signal for the remaining problem.
  - What does not work in ACP v1: `agy acp` 1.5.30 still negotiates `protocolVersion: 1`. Non-daemon background tasks
    (`IsDaemon: false`, e.g., backgrounded `run_command`s, subagents, `schedule` timers) hold `session/prompt` open
    until they exit and Antigravity wakes up to report their result. `usage_update` fires at the end of every
    intermediate LLM step (5–18 ms before each `tool_call`), not only at end-of-reply, so `usage_update` alone cannot
    distinguish idle from a multi-step tool loop. A pure ACP v1 timing heuristic (`agent_message_chunk` + `usage_update`
    - quiet window) would be non-deterministic across supervisor restarts, fragile on slow tool launches or silent
      turns, and still force protocol/GUI/`/clear`/Restart-consent churn that ACP v2 replaces.
  - T3 Code precedent: T3 Code hit the same ACP v1 wall and had to build a five-layer workaround — per-reply
    `usage_update` tracking, tool classification (`IsDaemon` / `schedule`), a ~10 s post-reply grace followed by reading
    Antigravity's private on-disk session files/inbox to confirm no pending tools or unread wake messages, detaching
    background commands while pinning the `agy` process, and four overlapping watchdogs (3 s / 10 s / 2 min / 15 min /
    30 min) — and still has residual parallel-wake races, private disk-format fragility, and stuck-running bugs.

- **Idle CPU of the GPUI desktop app.** Accepted for now on 2026-11-16: an idle window with one running session uses
  about 3.05-3.09% CPU on the test Mac (Apple silicon), against 1.61-1.62% for the last browser-UI build in the same
  session. Frames are back to the old app's rate (3.0 changed frames a second, after the cursor blink was aligned with
  the running pulse); the whole gap is cost per frame, about 4.4 ms against 1.8 ms, spread over the session list (+0.86
  ms), the session header and tabs (+0.76 ms), whole-tree layout (+0.74 ms) and the shared buttons. Most of it is GPUI's
  own per-element work. Levers looked at and not taken: lighter Button and IconButton (about 1% of a frame), repainting
  only the pulsing dot (a vendored GPUI patch; helps only pulse frames), and caching the session list and header behind
  the cache wrapper, the one large lever, which drops a cached view's screen-reader information unless GPUI is patched
  to replay it. Look into caching with that patch, or another way to cut per-element cost.

- **Cut the new desktop app's idle CPU with a large running fleet.** The helm's part is done (#5111 to #5120): a running
  fleet used to make the embedded helm refresh a host and recompute everything the window shows about once a second, and
  now does so about once every ten seconds. Measured on 2026-11-26 on the shared test Mac's VM, with 500 sessions on one
  remote host, before and after that stack (VM numbers, not comparable with the older figures from the physical test
  Mac): running fleet, window in front, 6.7% to 5.3%; running, window in the background, 4.1% to 2.5%; idle fleet in
  front, 3.7% to 3.1%; idle in the background, 1.1% to 0.7%. With the fleet running and the window in the background,
  the helm went from about 64% of the app's samples to about 9%. Nearly all of what is left is whole-window redraws:
  about one frame a second in the background (the open session's terminal kept printing), about 3.5 a second in front
  with a running fleet (the running pulse) and about 3 with an idle one (the cursor blink). A frame costs about the same
  at any fleet size, except the session list's per-frame pass over every session, which the investigation measured at
  about 1.75 ms per frame with 12 sessions and 3 ms with 500. With nothing drawn, most of what remains was GPUI's
  display link waking the app on every display refresh. `lore/2026-11-26-desktop-idle-cpu.md` has the investigation's
  measurements and ranks the remaining fixes; the Maybe later entry "Revisit the desktop app idle CPU findings" tracks
  the same fixes, and cheaper frames overlap with "Idle CPU of the GPUI desktop app". Asked for on 2026-11-14; narrowed
  to what remains on 2026-11-26.

- **Adopt ACP v2's prompt lifecycle and background work once harnesses ship it.** ACP v1, which Farhelm and every
  integrated agent speak today, ends a turn only when the agent answers `session/prompt` and leaves a prompt sent
  mid-turn undefined, which is why Antigravity's mid-turn prompts (R-7SXR6) are per harness. ACP v2 fixes this in the
  protocol. Its prompt lifecycle (https://agentclientprotocol.com/rfds/v2/prompt.md) lets a client send `session/prompt`
  while the agent works, answers it once the message is inserted rather than when the turn ends, and reports `running` /
  `requires_action` / `idle` (with the stop reason) as a `state_update`. Its background work
  (https://agentclientprotocol.com/rfds/v2/background-work.md) says `idle` means ready for a new prompt even while
  background terminals, tool calls and subagents run, listed in a `background` field. Both moved to Preview on
  2026-11-20, behind the `unstable_protocol_v2` feature, and can only stabilize in protocol version 2; explicit queueing
  and steering are left to a later RFD. As of 2026-11-18, `claude-agent-acp` and `codex-acp` implemented the prompt
  lifecycle and `claude-agent-acp` and Zed the background list. To check a harness: send `initialize` with
  `protocolVersion: 2` and see which version it answers (`agy acp` 1.5.28 answered 1 on 2026-12-10), then look for
  `state_update` and `background` in its session updates. Once an integrated harness speaks v2, implement v2 in
  Farhelm's ACP client and drop that harness's v1 per-harness workaround.

- **Built-in questions tool.** A built-in questions tool in the style of the interactive artifacts: how an agent asks
  the user a structured question (multiple choice, say), presented like those artifacts rather than as plain text.

- Initial version of agent2agent comms.

- **Re-assess letting agents prompt running sessions.** `farhelm agent prompt` (an agent sending a message into another
  session's running Claude or Codex agent) landed and was turned off before any release: the helm refuses every such
  request, and the command is hidden from agents. One gap remains where a delivered message could do something the user
  never agreed to. The "is it waiting on a question?" check uses a status reading up to about two seconds old, so a
  permission or trust question that appears in that window, or right after the agent starts, can receive the message and
  its Enter as its answer. Re-enabling means fixing that gap or deciding to accept it, then setting
  `AGENT_PROMPTS_ENABLED` in `crates/farhelm-helm/src/agent_requests.rs` to true, unhiding the CLI verb, restoring its
  agent instructions and docs, un-ignoring the end-to-end delivery tests, and writing a new changelog fragment. The
  design is kept as history in `spec-lore/crates/farhelm-helm/src/agent_requests/HISTORY.md` (R-FYSVC).

- **Search sessions by content or action.** Let the user find a session by what happened in it — which session ran a
  certain task, command, or produced a given output — rather than only by name. What gets indexed and how the search is
  exposed are TBD.

- **Make auto-tunneling safe.** Figure out how to make auto-tunneling properly safe: can we use some hostname trick so
  the service does not present as localhost? TBD. Pinggy? TBD.

- **Release stable from the approved RC without rebuilding.** When an RC has been built and declared correct, releasing
  stable should default to promoting that RC's artifacts, not rebuilding everything for the stable tag. Today a stable
  is cut from main and the tag-triggered workflow builds every target afresh, so stable binaries differ from the
  approved RC's even when nothing changed. First find out what prevents reusing the RC builds: whether cargo-dist (the
  generated `release.yml`, driven by `dist-workspace.toml`) can publish the RC's artifacts under the stable version, and
  what the release commit, version settlement, curated notes and the maintainer's signing of the six payloads demand of
  the build.

- **Revisit drawing inactive windows at full frame rate.** The new desktop app draws a window at full rate even when
  another app is in front, matching the old app, instead of GPUI's default cap of 30 frames a second. That keeps output
  scrolling smoothly in a window you are watching but not using, at the cost of more drawing (and battery) while output
  scrolls in a background window, which is common while agents work. Decided on 2026-11-13 to match today; revisit the
  tradeoff.

- **Command and control drop-down on Command-backtick.** command and control bound to `` command-` `` (drops down)

- **Agent-operable config through command and control.** agent operable config through command and control

## Doc todo

## Tricky bugs

## Deflake

- **Farhelm's check for systemd can kill its throwaway scope too early and decide that systemd isn't answering.** The
  check in `crates/farhelm-supervisor/src/scope.rs` (`probe_once`) kills the scope as soon as systemd lists it, which
  can be before the process is in it. The kill then reaches nothing and the check gives up after 15 seconds. Tests that
  need systemd skip themselves without failing, as
  `scoped_podman::failed_podman_stop_warns_on_restart_and_in_the_delete_reply` in
  `crates/farhelm/tests/e2e/scoped_podman.rs` and its neighbors did on two machines. A user's first session could be
  refused the same way, and work on the next try. Waiting until the scope is active before the kill looks like the fix:
  in a script with the same steps, 82 of 100 scopes survived the early kill and none of 100 the later one. Evidence and
  run ids are in `FLAKES.md`, 2026-12-25.
- **A test about a user's own tmux inside a session can check its setup before tmux has finished it.**
  `session_lifecycle::a_scoped_stop_leaves_jobs_in_a_session_started_stock_tmux_server` in
  `crates/farhelm/tests/e2e/session_lifecycle.rs` expects tmux to have moved its pane into a systemd scope of its own,
  but looks as soon as the pane's program runs. tmux makes that move a few milliseconds later. It failed once in a large
  run. Waiting for the pane's new scope, with a limit, before the check looks like the fix. Farhelm itself isn't
  affected. Evidence and run ids are in `FLAKES.md`, 2026-12-25.

### Difficult deflake

- **A test about a session whose terminal program refuses to start can get another reason than the refusal.**
  `service::handlers::tests::github_checkout_dispatch_paths_preserve_authority_and_require_configuration` in
  `crates/farhelm-supervisor/src/service/handlers.rs` starts a stand-in that refuses and exits at once. Farhelm
  sometimes finds it gone when it looks up the new process, and reports that instead. It failed 164 of 400 times on an
  x86-64 machine. Making the stand-in (`refusable_host_program` in `crates/farhelm-supervisor/src/service/core.rs`) read
  its input to the end before it refuses fixes it: 0 of 400. Evidence is in `FLAKES.md`, 2026-12-26.

## Broken tests

## Code cleanup

### Turning rules into structure

A 2026-10-19 assessment of about 530 recent product fixes found that most were an agent missing a rule, written as prose
or per-call-site discipline, at one place when a sibling path already followed it. The five refactors chosen from it
landed on 2026-10-21. A second assessment that day found that recurring fixes had since moved mostly to UI state and
interaction. After an adversarial review, the maintainer chose the five behavior-preserving refactors below, each of
which makes one such rule something a type, a single owner or a default enforces. A behavior change aligned with the
problem a refactor targets (making drifted copies consistent, say) is allowed in its own `fix:` PR; unrelated changes
are not.

## Maybe later

- **Decide how terminal snapshots are supposed to work.** Every checkpoint of a terminal in a terminal host encodes the
  whole terminal (screen, up to 12,000 lines of scrollback, modes) into one self-contained blob, even though most of the
  scrollback has not changed since the previous snapshot. That repeated work is what makes typing pause during a
  checkpoint and what makes the burst at an orderly supervisor stop expensive. The plans `faster-snapshot-encoder` and
  `stop-checkpoint-burst` only make today's whole-terminal encode cheaper and rarer. The maintainer takes a position
  first, in particular on whether snapshots should be maintained incrementally, and implementation follows. Two shapes
  came up while planning those plans: incremental on the host (a base snapshot plus a chain of changes, which needs a
  new snapshot format and a protocol change for hosts that outlive every release), or incremental in the supervisor
  (cache the encoded bytes of history rows and re-encode only the screen and new rows, producing the same v1 blob as
  today). The repository records no reason for the original choice of whole snapshots.

- **Revisit the desktop app idle CPU findings.** `lore/2026-11-26-desktop-idle-cpu.md` records where the desktop app's
  idle CPU goes and how it grows with the number of running sessions, with fixes ranked by improvement per unit of added
  complexity. The first two were taken up at once; revisit the rest (pausing GPUI's display link when nothing needs
  drawing, fewer or cheaper frames in front, and the ones not recommended then) and whether the numbers still hold.

- **Reconsider terminal-native as a style for the app.** Direction 8 in
  [the dialog directions mockup](https://snippets.scode.org/s/farhelm-dialog-directions/) (everything in the terminal
  font, a prompt and block caret, fzf-style counts, dashed rules) was well liked, but the launcher's look won for the
  Cmd+K, Cmd+J and Cmd+L dialogs because it is consistent with what the launcher and Settings already have. Reconsider
  it as a general style.

- **Restore deleted sessions.** Support undeleting a session that is in the trash. Consider supporting undelete for
  sessions without a managed checkout too, by retaining their metadata. Don't forget name recycling: we probably want
  some kind of quarantine on names so that they aren't immediately recycled, so that restoring a session can be done
  without changing the absolute path to its checkout.

- **Crappy model warning.** Let the user pick a list of models they never want to run. Warn when an agent's TUI
  indicates that one of those models is being used anyway.

- **Let an agent delete its own session.** `farhelm agent delete` refuses a session's own id (plan
  `agent-delete-and-prompt`), because the request holds a lock keyed by the asking session that the delete would wait
  on, and the session's credential is revoked mid-request; R-RAFEN declines `farhelm agent replace` for the same reason.
  Allowing it needs a shape where the helm answers first and deletes afterwards. Decided 2026-10-16 while planning agent
  deletion.

- **Guard the website's install command against a rogue change.** Add automated protection so that an agent cannot
  replace the `curl … | sh` install command on the docs website without the maintainer noticing. The command is what new
  users paste into a shell unread, and it appears in three places (the site header, the Install page, and the README)
  that nothing checks today. Agents land changes to main without the maintainer reviewing each one (the plans monitor
  does, for one) and can trigger a website deploy, so a changed command could reach the live site unseen. What the
  protection checks, and where (the website build, a check against the live site, an alert to the maintainer), is to be
  decided when the entry is planned.

- **Decide what the process sweep still has to do on Linux.** Every new launch, Restart and terminal tab on Linux runs
  in its own systemd scope. The walk down from the process numbers of a session's terminals has one job left there:
  sessions and tabs an earlier release started without a scope, until they are restarted or closed. Decide when it can
  go, which would also remove on Linux the short process-number reuse race R-AZJV7 accepts for now. Decide too whether
  the environment-marker sweep stays as a backstop for a process that left the scope but kept the session marker (an
  agent running `systemd-run --user --scope`, say). R-YQ043 already accepts that such a process can survive when the
  scope is confirmed gone, so the sweep is no dependable backstop today. Settle it together with what process cleanup
  promises on macOS. From plan `require-systemd-linux`.

- **Decide what process cleanup promises on macOS.** macOS offers Farhelm no equivalent of a cgroup scope. launchd
  tracks a job by its process group, which `setsid` escapes, and the kernel's coalitions, the closest analogue, are as
  far as we know private API (not verified). So Stop and Delete there rely on the walk down from the terminal's process
  and the environment marker, with the residuals R-VWAAM and R-EWWP0 list. Work out what Farhelm should promise and do
  on macOS, and how much of that machinery earns its keep: for example whether the walk from the terminals' process
  numbers is worth it, and whether the short process-number reuse races R-AZJV7 accepted on 2026-10-05 as an interim
  measure should stay accepted for good.

- Close the read side of what attached hosts can learn about the fleet. Acting across hosts already needs the user's
  approval (or the requesting host's "run farhelm commands without asking" setting), but any attached host can still
  read the fleet-wide session and host listings and, through an approved spawn that applies a template, any template's
  full contents including command lines, and through an approved clone any session's command line; R-18NTD and R-R09QX
  accept that only until this lands. The end state: only explicitly trusted environments may interrogate other hosts'
  session and template data. Preserve the eventual ability for agents to orchestrate sessions across hosts through an
  explicitly authorized launch policy, potentially trusted templates, without a card for every step.

- Support agents' native voice modes by piping audio through the helm to the supervisor and onward to the agent. Assess
  feasibility later, including how agents accept audio and what transport or audio-device integration would be needed;
  this entry does not commit to a design.

- Take a pre-upgrade backup of the on-disk state so a release can be rolled back. Rerunning the installer pinned to an
  older `FARHELM_VERSION` swaps the binaries back cleanly, but it does not make a downgrade work: both stores refuse to
  open a database whose `user_version` is above what the binary understands (deliberately — misreading is worse than
  refusing), so any release that bumps a schema (0.3.0 takes both the helm and the supervisor from 14 to 15) leaves the
  older binary unable to open the state it finds. Today the only rollback is a state-directory backup taken by hand
  before upgrading (the 2026-08-31 upgrade kept one next to the old binary), and remote hosts updated by the helm have
  the same problem for their own supervisor state with nobody taking a backup at all. Wanted: the upgrade paths — the
  installer for the local machine, and the helm's host update for remote ones — snapshot the state directory (a copy, or
  SQLite's backup API, taken while the old version is stopped) before the new version first opens it, keep a bounded
  number of such snapshots, and document the restore. Noted 2026-09-03 while cutting 0.3.0-rc.1.

- **Pluggable host creation.** Let users plug in their own scripts that spawn and destroy hosts for sessions to run on,
  rather than Farhelm knowing each provider itself. Related to Tensorlake hosts, which build one specific provider in.

- Sandboxed agents with scoped GitLab credentials, especially on Tensorlake hosts: give an agent a token that reaches
  only the repositories it works on, minted per sandbox. GitLab rather than GitHub because GitLab lets the token
  creation be automated, while GitHub's scoped tokens have to be created by hand in a browser.

- Extend container sessions to macOS container hosts, help users prepare or obtain images, and consider stronger
  isolation beyond the experimental Linux rootless Podman support.

- **"Learn more" links from the GUI to the docs.** Once the official documentation lives at a stable URL, add direct
  "Learn more…" style links in various places in the GUI that point at the relevant documentation page. Which places get
  one is to be decided when this is picked up.

- **In-app intro guide.** Build an introductory guide into the app itself, so a new user can learn Farhelm's core
  concepts and first steps without leaving it. Form and content are to be decided when this is picked up.

- **Let the Mac's supervisor outlive the desktop app.** The local supervisor now keeps running after the app quits, but
  the helm lives in the app, so until the app is reopened the agents' `farhelm` commands that need it (`farhelm spawn`,
  and the `farhelm agent` verbs) fail inside those sessions, and nothing restarts a supervisor that crashes while the
  app is closed or starts one at login. Consider a launchd agent like the Linux systemd units, so that those commands,
  and the skills and command-line features built on them, keep working with the app closed. Deferred 2026-10-04 while
  planning `plans/queue/hook-report-files.md`, which keeps conversation tracking working without a supervisor and states
  this gap in the spec as expected for now.

- **Investigate harness-native notifications.** Claude Code and Codex can raise desktop notifications themselves, by
  writing terminal escape codes that a supporting terminal turns into a system notification. Claude Code picks the
  channel with its `preferredNotifChannel` setting (in `/config`; values such as `iterm2`, `ghostty`, `kitty` or
  `terminal_bell`) and fires when it needs the user: a permission prompt, or sitting idle waiting for input. Codex does
  it with `notifications = true` under `[tui]` in `~/.codex/config.toml`, and fires when a turn finishes and on approval
  requests. Inside Farhelm those codes reach the supervisor's own terminal emulator, which does nothing with them, so
  they end in Farhelm's terminal rather than a native terminal app. Investigate what Farhelm could do with them: surface
  them as client notifications, use them as a status signal, or nothing. Related to the ntfy.sh entry under Near term.

- **"Phone home" supervisors.** Allow supervisors to come up and register themselves with the helm, instead of being set
  up or pushed from the helm, so hosts show up dynamically as they come and go.

- **Tagging/capabilities for hosts and sessions.** Add tagging/capabilities so an agent can say "do X on a session on a
  host with capabilities Y" rather than naming specific hosts or sessions.

- **Trust zones.** A trust zone is scoped to a project and carries certain credentials; a session in a trust zone may
  spawn other sessions in the same zone, on hosts that allow that zone.

- **Consider a "project" concept that is not a session or a repo.** A project would be an object that lives across
  sessions and can span repositories, owning things that belong to the work rather than to any one session or checkout:
  its own identity, context, skills, a favicon, memory, and similar. Whether Farhelm has such a concept, what it owns,
  and how it is created and selected are all TBD.

- **Make the session list scale past its 500-session ceiling.** Each host lists at most 500 sessions and the helm's list
  across hosts at most 500, by design (R-H5R6G, R-39S32), and the `session-limit-notice` plan only tells the user
  through the rail bell when a ceiling is hit. If people do run that many sessions, make the list scale instead.
  Recorded by the maintainer on 2026-11-18 while planning that notice.

- **Restore automatic recovery from a withdrawn waiting update.** On 2026-10-14 the signed release advisories plan was
  narrowed to warning about a withdrawn running version and refusing to install a withdrawn release; a withdrawn release
  that is already installed and waiting for a restart now needs manual recovery, and an ordinary relaunch may still open
  it. The plan, with the blocked question and the decision, is
  https://github.com/scode/farhelm/blob/d8f02862ce4014255d02d4383910999b61c85dbb/plans/queue/release-advisories.md.
  Automatic replacement was blocked by what execution found about supervisor startup: a supervisor claims its state and
  migrates its session database before it checks tmux and before it records its running version. If startup fails or
  stops in that window, the database is newer than the record says (or there is no record), so an update check that
  trusts the record could install an older release that then refuses the database. The ordering exists in shipped
  releases (v0.28.2 included) and was reproduced with a migration from schema 30 to 31 followed by a tmux refusal while
  the record still named 0.23.0. The follow-up: have a supervisor durably record the version it is about to run before
  it can migrate any state, handle compatibility conservatively when it cannot be established (existing installations
  and interrupted startups included, without treating old records as trustworthy retroactively), check how commands
  inside sessions select a binary under the new meaning of the record, and then restore the automatic replacement. Start
  with a focused review of supervisor startup and interruption before implementing.

- **A UI activity log that feedback can include.** Keep a timestamped log of what the UI did (dialogs, focus, shortcuts,
  requests to the helm and how long they took), and add an "Include application logs" checkbox to Send feedback. The
  point is general: whenever "I did X and something odd happened" or "I did X and it took about 5 seconds" comes up, the
  maintainer files feedback right after noticing, and the log says what actually happened and where the time went,
  instead of an agent guessing from code. The motivating example: a launch typed as `gh:owner/repo` sometimes ended up
  as a session named exactly that in the wrong repository, and code reading could only speculate that the "Rename
  session" prompt after a quick launch took the typing. A log reading "shortcut ⌘P → quick launch; dialog opened: Rename
  session (after quick launch); focus → rename field; typed 11 characters; Enter → submitted" would have settled it in
  one report.

  What to log: semantic events, not raw input. Which shortcut matched and which action it dispatched; dialogs opening
  and closing, with their kind and why they opened where that differs (the post-quick-launch naming prompt versus an
  ordinary Rename); focus moving between named controls; submit, cancel and Escape; launches and other operations
  starting and completing; and every request to the helm with its start, end, outcome and duration. Timing is a
  first-class requirement, not a nicety: every event carries a monotonic timestamp with millisecond resolution (not only
  wall clock), and anything with a duration logs both ends, so "it took like 5 seconds" can be broken down into which
  request, wait or render was slow. Ideally the helm logs the same requests with its own timing under a request id the
  UI log also records, so a slow step can be split into UI, network, helm and host time; how far that correlation goes
  is a design question.

  Privacy, by construction rather than by care: never log typed characters, only counts ("typed 11 characters into
  Name"), since fields hold prompts, paths, repository and host names, and secrets such as API keys. Model events as a
  closed set of typed kinds rather than free-form strings, so a later edit cannot leak a session title or path by
  accident, and name controls by Farhelm's own labels, never by page content or peer-supplied values. Requests are
  logged by route shape, not by the ids, paths or names inside them. The checkbox reveals the exact log text that will
  be sent before Send, keeping the dialog's existing contract that what it shows is the whole submission. An update to
  the feedback rules (`CONTRACT/feedback-announcements-help.md`) has to state this promise.

  Shape: an in-memory ring buffer per window (last few hundred events or about 10 to 15 minutes, to be tuned), never
  written to disk and never sent anywhere until the box is ticked. This covers the "only noticed afterwards" case as
  long as feedback is filed soon after. Most events can come from a few shared places rather than per-call-site logging:
  the shared modal dialog component, the shortcut dispatcher, one page-wide focus listener, and the API client for
  request timing.

  Caveats:
  - Size. Feedback is capped today at a 4000-character message (shared by the UI, the helm and the farhelm.io endpoint)
    and a 64 KiB request body (the helm and the endpoint); the maintainer plans to raise those limits. Compress the log
    in the client before sending. The dialog still shows the uncompressed text.
  - Where the log lands. The endpoint files each submission as an issue in a private GitHub repository, and an issue
    body is limited to roughly 65,000 characters and is not a place for a compressed blob. The endpoint will need to
    decompress and split the log across comments, or store it elsewhere and link it; decide before building the client
    half.
  - Who can read it. Whoever can see that private repository can read every included log, which is one more reason the
    privacy rules above must hold without exception.
  - The helm side has no file logging yet (stderr only, per R-AC1JV and R-R9AQJ), so helm-side timing for a report would
    have to come from an in-memory buffer as well, or wait for file logging.

## Unbucketized
