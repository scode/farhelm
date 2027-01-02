# History: root

Dated decisions, retired designs, migrations and vendor observations behind the root module's rules: the root
`INTERNALS.md`, the product parts under `CONTRACT/` and the shared contracts under `SHARED/`. Read before changing or
removing a cited rule; nothing here is a current rule.

The first part of "Maintainer-confirmed decisions" dates each subsection of the old product spec's section of that name;
where a later entry describes one of those decisions at more length, it repeats the date.

## Claude (Farhelm) reads a message while it works

- 2027-01-02 (R-ATSYP, R-S4ME6) The maintainer wants a message to reach a working agent at once wherever the agent can
  take it, as in Claude Code and Codex (Farhelm), without a special key. It replaces holding every message until
  Claude's turn ends, and the planned separate "send now" key. Offline runs of Claude Code 2.1.354 ruled out
  `priority: "now"`. In every state it interrupts the turn instead of joining it: it aborted tools and subagents, cut
  the reply, discarded thinking and withdrew a waiting permission request or form. An ordinary message plus moving what
  runs to the background was read about 0.2 seconds later and lost none of that. Claude Code refused to move a command
  in its first three seconds or so and accepted once it had announced it as a task.

## Everything that waited goes in one turn

- 2027-01-02 (R-ATSYP, R-ACCKR, R-7SXR6) The maintainer had several messages queued in Claude (Farhelm), and it took one
  of them per turn, so it acted on the first without the corrections in the rest. They asked that an agent sees all that
  waited at once, and not only in Claude. This replaces sending the startup prompts one turn each (2026-12-10). Codex
  (Farhelm) did the same for messages sent with Ctrl+Enter, and Antigravity (Farhelm) cut each one short with the next.

## Antigravity (Farhelm) sets up a new conversation before switching

- 2027-01-02 (R-ATSYP, R-QHC43, R-0STE1, R-X3YRS): The maintainer decided that Antigravity (Farhelm) opens the new
  conversation of a `/clear` only once it is set up, as Codex (Farhelm) does. A Guarded `/clear` that fails goes on in
  the old conversation, and Escape can give up on it. The condition was that this happens only if something is actually
  broken, and never under reasonable circumstances. The conversation it dropped leaves no Skip permissions mark, since
  it never took a prompt. Codex (Farhelm) does mark the session then. The maintainer also accepted that the app holds
  messages during the setup too, so that closing the app loses them, and that without a time limit this can last until
  Escape. On 2026-12-24 that was accepted only until the agent named the new conversation. For the setup this replaces
  the 2026-12-13 decision to send them to the host at once. See plan `antigravity-background-clear`.

## Claude's model and effort above the prompt

- 2027-01-01 (R-QHC43, R-A6JEC) The strip showed neither for Claude (Farhelm). Claude's messages name its model but not
  its effort. The maintainer refused to show the effort chosen at launch instead. Claude can run at another level, for
  example under an organization's limit, and the user must be able to trust what the strip shows at any moment.
  Otherwise show nothing.
- 2027-01-01 (R-QHC43, R-A6JEC) Claude's hooks do name the effort in use, and its SDK gives the one for the next
  message, so the strip shows what they say. The maintainer allowed a value before the first turn only with complete
  confidence in it, and asked for an update the moment Claude signals another one. Runs against a local stand-in for the
  model showed why the launch's choice doesn't qualify. `CLAUDE_CODE_EFFORT_LEVEL`, `maxEffortLevel`, a model without
  the level and a skill each led to another level in the request. Adding the cap or the variable to the settings file
  changed an idle session. In all of them the SDK's answer and the hooks matched the request. They didn't when
  `CLAUDE_CODE_EXTRA_BODY` carried an effort, so then show none. An overloaded model takes the level of its fallback
  with it, which is why each report names both.

## Grok's private backend in custom commands

- 2027-01-01 (R-SJG9F, R-ZWC3B, R-4Y697, R-TPNTJ) The maintainer asked for Restart to work for a custom command that
  declares Grok Build and follows the guide. Before, only launches Farhelm composed carried `--no-leader`, so reports
  from such a command were refused and nothing said why. Declared commands now get the option through `{farhelm_args}`.
  Composed launches keep it in their stored commands: moving it there too was tried and dropped, because it changed the
  stored form of an unchanged launch, which a retried create and an agent's copy of a Guarded session are compared with.
  The ownership check used to want the option exactly once. It now accepts a repeat, which a script can cause by passing
  its own and forwarding Farhelm's. Grok 2.0.15 and 2.0.31 accept the repeated option, and refuse it with a value or
  beside `--leader`, so a repeat can't hide a shared backend. A command that passes `--leader` itself started before
  this change, so Farhelm adds nothing there.
- 2027-01-02 (R-SJG9F) The maintainer accepted that Farhelm can't see options inside a script. A script's own `--leader`
  then keeps Grok from starting, and of its own `--rules` and Farhelm's Grok uses only the last. Adding nothing for
  scripts was the alternative. It would have cost Restart and the `farhelm agent` instructions in every script.

## Grok's folder trust

- 2027-01-01 (R-NGR7Y, R-3WWNF, R-AHMF8, R-HMFAM) The maintainer chose a setting for Grok's folder trust, like Claude's.
  Passing `--trust` on every launch came first, on the belief that it lasted for the one run. Grok 2.0.31 turned out to
  save the folder in its own trust file, so the flag changes the user's Grok configuration, which was the reason
  Claude's trust is a setting. That choice was about the setting. That Grok trusts the whole git repository comes from
  Grok, and that sandboxes and containers get the flag with the switch off comes from R-WCNA4.
- 2027-01-02 (R-HMFAM, R-FEC0R, R-416A7, R-NGR7Y) A `--trust` in the user's own Custom permission flags was first left
  as one more flag on the card. It lasts just as long with the switch off, so the card now explains it, names the flag
  as the source, and the folder is pinned. Claude's exclusion of the home folder and its parents was considered for Grok
  and not needed: a live check had shown that Grok's trust of a plain folder doesn't cover the folders below it, and a
  later one that the same holds in a home folder that is a git repository.
- 2027-01-02 (R-QTED7, R-NGR7Y) Grok's `--cwd` became a reserved Custom flag after a review found that Grok trusts the
  folder it names while the approval card shows another. Unlike the other reserved flags it is also refused when an
  agent copies a saved session by Clone, inherited spawn or Replace, but only when that copy would trust a folder.
  Restart keeps it, and when it grants trust its card names the folder in the flag as the one trusted. The same review
  found that Grok's trust of an archived checkout passes to the next checkout at that path.
- 2027-01-02 (R-7WKQ4, R-NGR7Y, R-HMFAM) The maintainer chose to remove Grok's trust of a managed checkout when it goes,
  as for Claude. Farhelm had not touched Grok's trust file until then. The maintainer also accepted that Grok trusts the
  whole git repository.

## Stored records and the schema version

- 2027-01-01 (R-DEZFA) The maintainer chose to bump the database version whenever an older build couldn't read a stored
  record. The protocol already had such a rule for the same types, but nothing said it for the databases that keep them.
  A scan of the 40 release tags up to v0.49.0-rc.8 found no case among the protocol's types where it had been missed.
  The accepted cost is that going back a version is blocked somewhat more often.

## `/new` and `/resume` inside Grok

- 2027-01-02 (R-YA6QK, R-J5WYD) The maintainer accepted that Restart doesn't follow `/new` or `/resume` typed inside
  Grok properly. They had first asked for `/resume` to be fixed. The fix let a prompt choose the conversation, and a
  five-second wait kept out prompts that Grok queued and sent by itself. The maintainer rejected the timing guess. A
  rule without a timer was offered: prompts in a conversation that was still working when the user left it never count.
  They chose to keep Grok in its own terminal simple, and may fix this in a Grok that Farhelm draws itself instead.

## Replacing the agent in place

- 2026-12-31 (R-FWBYQ, R-6T2HM) The maintainer chose to keep the session and its tabs, clear the old transcript or
  scrollback and give the user the old conversation ID when known. Stop the agent first so two agents can't edit the
  same folder. A definitive failure restores the old session record but leaves the old agent stopped. A confirmed start
  counts even if the agent then fails.
- 2027-01-01 (R-FWBYQ, R-KTME5) The maintainer chose Restart's checks on a managed checkout. Starting a new session in
  the same folder could miss a changed checkout. A switch from chat to a terminal agent loses even undelivered messages,
  since there is no prompt box there. Source for both decisions is the effort `replace-agent-in-place`.
- 2027-01-01 (R-6T2HM) The maintainer accepted that replacing one chat with another can lose undelivered messages if the
  supervisor stops after recording the launch and before a new host holds them, even if the old host saved them. See the
  effort `replace-agent-in-place`, "While planning milestone 5".
- 2027-01-01 (R-FWBYQ, R-RZ3CE, R-BQ832) In the same effort the maintainer chose to allow replacement even when the old
  chat's history can't be read. When Farhelm can't tell whether the agent runs, replacement needs explicit consent even
  with confirmations skipped. It still has to establish that the old agent stopped before starting another.

## Grok Build's questions show as waiting

- 2027-01-01 (R-FN3KM, R-R817Q, R-9PXZ6, R-E7RV8) The maintainer asked for Grok Build's approval prompts to show the
  session as waiting ("For number one, let's just fix it"). That ends the settled decision to keep Grok on generic
  activity, for Grok Build 2.x only. The screen is read rather than Grok's `Notification` hook because Farhelm's hooks
  are opt-in, and most sessions would stay uncovered.

## Restoring a session whose agent changed

- 2026-12-31 (R-6BT3F) The maintainer limited the 2026-12-24 decision to later launches of the same agent. If the
  supervisor finds a later launch of another agent, the restored session shows as unknown and Restart refuses while that
  host remains. Delete and Replace in the app still work. Otherwise Farhelm could resume a conversation the user had
  already replaced. Source is the decision recorded in plan `tell-agents-apart`.
- 2027-01-01 (R-A2A3P, R-CR7XB, R-4MQ7F, R-Y0HXW, R-C34JG) The backup's status cannot speak for another agent. Dropping
  it keeps Delete and Replace asking under the existing rules. Restart can refuse even where Stop points to it, and a
  refusal cannot offer an unsaved conversation from another agent. These follow from R-6BT3F.
- 2027-01-01 (R-6BT3F) The decision covers switches between terminal and directly integrated agents in either direction.
  Plan `tell-agents-apart` kept the existing discovery limits. Restoring the launch files with the database can erase
  the only record leading to a newer host of the other kind.

## Missed credential deliveries before closing Settings

- 2027-01-01 (R-JTP60, R-NS0X3, R-MBG7X) The maintainer chose to keep track of whether the overview showed the report.
  Switching sections during delivery or having a later custom agent save fail could otherwise leave no reason for Close
  to stop. The refused draft takes precedence until resolved. From plan `unseen-credential-delivery-report`.

## Launch settings in the agent's session list

- 2026-12-31 (R-51PNZ, R-FK4GN, R-TFNEP) In the planning answers for `agent-session-launch-settings`, the maintainer
  accepted making launch settings readable wherever the session is listed, including the model, effort and custom agent
  ID as typed. An agent asked to replace a session can now keep the permissions the user didn't mention. This supersedes
  the blanket advice in `agent-replace` to ask which permissions to use.

## Replacing another session from the agent CLI

The maintainer confirmed these choices in plan `agent-replace`.

- 2026-12-31 (R-A2HGK, R-1SZ6C, R-CH25D, R-2YMN1) R-A2HGK succeeds R-RAFEN. An agent can switch another session to a
  different agent in the same checkout. Replacing itself would still kill the request mid-flight. In a sandbox or
  container it can replace only a neighbour in that environment. An agent outside cannot replace one inside.
- 2026-12-31 (R-2TJWS, R-RS4TZ, R-6QGPK, R-050NV, R-PSRNR, R-8C1PK, R-H87KX, R-A2A3P) One request and one card per
  session, even when switching several agents. The card covers both the launch and what deletion could stop or lose.
  Both existing command permissions cover Replace within their usual limits, even for a session whose last status is
  unreliable. Neither waives the YOLO rule or approval of an agent-chosen prefix. Check what the user allowed before
  starting and again at removal.
- 2026-12-31 (R-NSDWM, R-KWDGS, R-TFNEP) Launch flags describe the whole new launch. An agent must be able to specify
  permissions, including YOLO, because the new agent's default can be weaker or stronger than the old choice. The manual
  tells the agent to ask when the user hasn't specified permissions. A YOLO refusal leaves the choice with the user.
- 2026-12-31 (R-FEC0R, R-QK6P5, R-JRBR8, R-ZASES) Even a copied launch follows current workspace trust, like an agent's
  Clone. Pin every launch to the recorded folder and refuse a changed destination before asking. Without a recorded
  directory, use the current one and make no promise about keeping a checkout.
- 2026-12-31 (R-9H18Q, R-WP6AH, R-0HQSX, R-DEXZZ) An agent's card warns about unsent draft or recovery text in this
  window. The maintainer accepted that the editor stays usable, so a later edit can be lost. A host permission can skip
  the card entirely, losing text and, with `--stop-if-running`, closing open tabs without a question.
- 2026-12-31 (R-WPQ75, R-T99SW, R-H7K1G, R-V4P1S) An agent replacing the open session counts as a deletion elsewhere.
  The ordinary automatic choice usually opens the previously visited session. Only a Replace started in the app selects
  the replacement directly.
- 2026-12-31 (R-YMJV2, R-5ET5A, R-CP3RF, R-3SVK0, R-BBMQG, R-W9SPS) A partial result names both full IDs first for the
  agent, so it can check or delete the original instead of starting a third session. When both remain or may remain,
  tell the user too, by name in the notices bell. Even a timely reply can go unheard.

- 2027-01-01 (R-NSDWM) In the follow-up to `agent-replace`, the maintainer chose to accept a template's `~` or symlink
  spelling when the session host confirms it names the same folder. The CLI can ask the host before approval. The
  desktop forms keep their literal comparison.

retired: R-RAFEN

## Claude (Farhelm) in the home folder

- 2026-12-31 (R-83Q6H, R-A6JEC) The maintainer chose to let Claude (Farhelm) start in home and the folders above it. The
  `claude-conversation` plan had carried over the exception for terminal Claude's trust edit, which a mode that cannot
  ask about trust turned into a refusal. That exception keeps a saved trust entry from covering everything below home
  (R-40REP). Claude (Farhelm) saves none, still needs the trust switch, and the launcher falls back to home. This
  replaces the home exclusion in the 2026-12-30 decision below.

## Credential delivery reports in Settings

- 2026-12-31 (R-4G1V6, R-JTP60, R-GS2BM) An empty replacement could look like a successful retry because it cleared the
  warning without sending anything to the hosts. The maintainer confirmed blocking blank replacements in Settings while
  keeping the helm API unchanged. The report stays until that credential is deleted or replaced without failures, or a
  newer report takes its place. Since it can outlast unrelated edits, the maintainer wanted the credential named in the
  banner and each host's line, with help explaining both ways to retry (replace it again or choose Retry in Hosts). See
  plan `credential-save-and-close-guards`.

## Context after compaction

- 2026-12-31 (R-A2BX8) A running Claude session may keep its adapter through a supervisor update. New sessions use
  version 2 so adding manual compaction leaves the original protocol intact.

- 2026-12-31 (R-K9N6P) The maintainer approved using the public Codex implementation to interpret recomputed usage for
  display. The exception covers the estimate and its ordering during a verified manual compaction. It does not authorize
  new control interfaces.

- 2026-12-31 (R-KYVNC, R-QHC43, R-G9FHQ, R-ATSYP, R-H7VBZ, R-YC4WY, R-0STE1, R-P2FZ3, R-3VV6W, R-KAMR0, R-8XZ82) The
  maintainer chose a separate manual action. Sending the same characters to an agent must remain possible. Compaction
  can cost tokens, so a highlight the user has yet to see cannot start it. Keep drafts editable and pause sends only in
  this conversation. Forwarding the action shows attention even if the agent refuses it. Passive readings do not. Mark
  estimates so the user can tell them from the usage of a model call.

## Recipe messages after configuration import

- 2026-12-31 (R-5YFKT, R-YBFYG) An import can restore a deleted recipe without going through the editor, leaving a
  warning from the old Delete under the restored recipe. In review of #7217 the maintainer accepted clearing old recipe
  messages even when the import reply is lost. If the import did nothing, retrying can show the error again.

## Local prompt file names

- 2026-12-30 (R-039HR, R-CJ1T5) The maintainer confirmed a narrow exception to the 2026-10-01 refusal. On Unix
  `--prompt-file` opens the exact local path and requires UTF-8 text. Errors can display distinct names alike. Source is
  the review of `agent-cli-errors-and-help` in `efforts/user-experience-tweaks.md`.

## Duplicate host entries

- 2026-12-31 (R-JWFRY, R-SMCM7) The maintainer confirmed during planning for `duplicate-host-refusal-lookup` that
  Uninstall, session and checkout cache refusals and container checks should show the matching Farhelm ID, name only a
  confirmed current holder and direct users to Hosts for help. More than two entries can report the same ID.
- 2026-12-30 (R-JWFRY, R-0JSSM, R-X4HJ6) The maintainer confirmed that matching Farhelm IDs alone can't tell us whether
  two entries reach the same machine. The earlier advice could cost the user the working entry and its settings. Check
  who still holds the ID before naming an entry. For two SSH entries, let the user decide which to keep. The December 26
  recovery still applies when an extra SSH entry holds the built-in entry's ID. Remove the extra entry and choose Retry
  on the built-in entry. See plan `host-identity-and-retry-guidance`.

## Antigravity history after a reboot

- 2026-12-30 (R-TK73X, R-KZ016, R-8Y3CF) After a reboot Antigravity could resume the conversation and answer questions
  about it while showing none of the earlier messages. Plan `antigravity-restart-history` asks for the agent's replay
  first when there's no conversation content left to carry. The 2026-12-08 choice still holds. Resume keeps the
  transcript, load replaces it. Losing the process that kept the transcript needn't lose the agent's copy. An unreadable
  process still blocks Restart.

## Dismissing tab close messages

- 2026-12-30 (R-W9PAV, R-6V6DF) A double-click on Dismiss could reach a terminal or another control after the line
  disappeared. The session outcome guard now covers tab closes too. Dismissing a refusal discards the pending window
  notice so it won't resurface. A waiting line still has an unresolved close, so the bell continues to report late
  problems. From plan `terminal-links-and-chrome-polish`.

## Terminal cursor contrast

- 2026-12-30 (R-GC548) A pale cursor could disappear on a light cell. Swapping the theme's two cursor colors there keeps
  it visible while honoring the 2026-11-21 decision to ignore colors set by the program. From plan
  `terminal-links-and-chrome-polish`.

## Reading back in a direct agent's chat

- 2026-12-29 (R-P2FZ3) The new-lines button used to leave no way to jump back with the pointer until the agent wrote
  something. It now says `↓ Latest` while reading back even in a finished conversation. The scrollbar fits in the right
  padding so it takes no room from the text. Once the conversation overflows, selecting rows holds them in place as
  output arrives below. Short conversations still move up as decided on 2026-12-24. See plan
  `chat-transcript-layout-and-copy`.

## Local supervisor recovery

- 2026-12-30 (R-JPHQX, R-08DR0) The retry label and spinner suggested waiting when no local supervisor was running.
  Farhelm keeps probing but doesn't start that supervisor until the app reopens (R-QG9WJ). Source: plan
  `host-connection-and-ssh-diagnostics`.

## Copying permission requests

- 2026-12-29 (R-N40W8, R-NZ6AQ) The maintainer chose to copy the raw text of a waiting permission request and warn on
  hover when it has hidden characters. The bar still shows those characters escaped. See `permission-copy-format` in the
  planning questions for `prompt-and-form-ergonomics`.

## Chat diagnostics

- 2026-12-29 (R-07RYQ, R-TVR0D) The maintainer narrowed the 2026-12-08 and 2026-12-10 decisions for chat output. The
  host removes formatting and progress text that was overwritten in stderr and command output. Approval text stays
  intact. The app still escapes everything it receives.

- 2026-12-29 (R-0HQSX, R-20EX4, R-P0G71) A ready agent's unexplained crash now shows its last error output without
  changing Exited. Direct launches keep Git quiet to make room for hook failures. The maintainer chose the ordinary
  transcript limits over a separate forty-line limit. This replaces the 2026-12-13 approval of the bounded notices and
  the trailing lines. It also narrows that approval's third part (and that part of the 2026-12-12 triage decision
  `trailing-replay-startup-notices.md`): a bounded prefix is still kept ahead of a long replay in snapshots, but only
  from notices the 2 MiB / 8,192-event ring still holds, since the maintainer also approved removing the pinning that
  kept them there.

## Maintainer-confirmed decisions

- 2026-12-30 (R-83Q6H, R-CF5ZA, R-VMD4Q, R-QWGG7, R-3WWNF, R-ZASES, R-FEC0R, R-84Y3C, R-JRBR8, R-Q301Y, R-M0BRM) The
  `claude-conversation` plan keeps the best-effort trust edit specific to terminal Claude. The SDK can't ask about
  folder trust. Each launch or resume needs the current trust switch as well as the user's consent on this helm. An
  agent's approval card grants neither. A retry keeps the accepted checkout configuration but still needs both switches.
  Pin the resolved folder through approval and launch. Refuse home and its ancestors. Explain that project hooks,
  commands and servers may run without asking.

- 2026-12-30 (R-AP3N5, R-XAMK5, R-2DFP2, R-W0R12, R-ZHVGQ) The maintainer approved a single opt-in per helm for Claude
  (Farhelm) in the `claude-conversation` plan. An existing Claude folder trust choice says nothing about whether the
  user accepts the risk of using their account through the SDK. On an interactive Restart, including from the
  interrupted card, ask to enable it only while disabled.

- 2026-12-30 (R-GGZXH, R-X7A0R) The `claude-conversation` plan adds Claude (Farhelm) as a third experimental
  integration. Terminal Claude remains the default when the user picks only a Claude model.
- 2026-12-28 (R-27FD6, R-6VHWT, R-3J7J9) The `claude-conversation` plan defers dictation for Claude (Farhelm). Users can
  still attach host paths. Farhelm explains the limitation before they start recording.
- 2026-12-28 (R-P2FZ3, R-MG4R6) The `claude-conversation` plan limits reasoning in the Agent tab to summaries Claude
  supplies. Child progress goes in the existing pinned rows. A child can report progress before Farhelm knows its
  assignment.

- 2026-12-28 (R-ANJE2, R-035YF, R-WZ1M0, R-0QJFB, R-EM332) The `claude-conversation` plan keeps the start hook for
  terminal Claude. Claude (Farhelm) needs a freshly rendered system prompt on resume so Restart can remove a previously
  enabled instruction. Clearing the conversation keeps the running session's instructions. Settings lists Claude
  (Farhelm) only when the launcher offers it. Its startup warnings go to the Agent tab because the agent has no
  terminal.

- 2026-12-29 (R-THAAP): the maintainer chose to pin Save as template's refusals and saving status in the launcher's
  messages area below the footer. At the default window size the old line at the end of the checklist was out of view
  after Enter in the name field. Source: planning question save-panel-refusal-placement of template-dialog-polish.

- 2026-12-29 R-8ZHNE, R-D008V, R-0RC7R, R-NBDPZ — The maintainer chose to name known sessions only in the Hosts
  questions before Delete and Suspend. The list comes from a fresh read on the press. It can be incomplete, so Delete
  still warns about every session. The Details rows stay unchanged. See the `filtered-host-session-rename-refresh`
  answer in `hosts-panel-provisioning`.

- 2026-12-29 (R-4WMYZ, R-4M6RN, R-F23P4) The maintainer chose to end the pointer order hold when this window's own menu
  group move, New group or Ungroup succeeds. This shows the result immediately without moving rows within a held layout.
  See planning question `menu-group-changes-hold-behavior` in `session-list-nav-switcher`.

- 2026-12-28 (R-3J7J9, R-27FD6) The maintainer chose to keep the local recording on its bar if its draft moved into
  prompt history before upload finished. Quit and Replace can lose history without asking. A later Send to the same
  session can reuse the host file. See triage outcome `trailing-recording-delivered-history-loses-local.md`.

- 2026-12-28 (R-DEXZZ, R-0HQSX, R-WCVME) A Replace warning could cover an earlier draft and miss a message typed while
  Replace ran or waited for YOLO confirmation. In triage the maintainer chose to keep the source chat's prompt box
  read-only from confirmation through that wait, with the draft available to copy and Cancel beside the box while the
  question waits. A message already sent can still fail, so answering the question checks for new recovery text even if
  the warning covered an earlier draft or recovery copy. On 2026-12-29 the maintainer confirmed that a host timeout
  leaves the box read-only with a timeout note for as long as Replace's waiting line lasts. The host can still finish
  replacing the session. See plan `replace-readonly-prompt-box`.

- 2026-12-29 (R-DEXZZ, R-0HQSX, R-FYHV7) Plan `session-errors-and-retry` lets the user hide the session's waiting line.
  The same timeout note and lock on the prompt box last as long as the line would have lasted without Dismiss. Hiding
  the line says nothing about whether the host will finish replacing the session.

- 2026-12-28 (R-KXZG3, R-1Q9ZE, R-GW0RR, R-B1E1E, R-H5R7V) The maintainer approved the same 1,000,000-cell surplus for
  live resizes as for checkpoint recovery. A program can redraw between width changes without ever scrolling, growing
  history indefinitely. Beyond one maximum screen of surplus, resizing can displace older content and shows the same
  notice as output eviction. It still does not advance the checkpoint countdown. See triage outcome
  `trailing-repeated-primary-screen-redraws-across.md`.

- 2026-12-29 (R-ZGZWJ, R-1K60C) A tab could open while the user read the Always allow notes, leaving the change from
  refusing Stop to closing tabs out of sight. On December 28 the maintainer chose to pin a live tab summary above the
  answers (`trailing-stop-card-drop-zero-tab.md`). On December 29 the maintainer confirmed Option A1 for windows too
  short to pin it. Each change in tab status scrolls the summary into view once without moving focus.

- 2026-12-28 (R-YPHS5, R-A646P) The maintainer chose to show higher permissions before a quick second action can launch
  an agent, even on hosts that skip YOLO confirmation (`trailing-enter-launch-agent-higher-permissions.md`). The
  2026-12-29 plan covers Space, clicks and model picks as well as Enter, and keeps a direct Enter on YOLO a single
  action. The maintainer also chose a fixed label so the mode remains visible when the permission controls scroll out of
  view (`trailing-first-enter-leave-higher-mode.md`). On 2026-12-29 the maintainer confirmed the label belongs to the
  left of Cancel on the Agent tab only.

- 2026-12-28 (R-JZ3D1) The maintainer kept the 2026-10-10 allowance for signalling process numbers recorded in the same
  run and asked to explain it. Reuse is unlikely during short tests and rechecking throughout the tools would complicate
  them. See triage outcome `hangup-helper-number-reuse.md`.

- 2026-12-28 (R-EF0DR, R-FF6BP, R-SRER9, R-XRXV5) The maintainer accepted the Linux scope limitation for unsupported
  nested runs. On 2026-12-29 the maintainer confirmed that a clear refusal is warranted only where cheap and trivial.
  See triage outcome `nested-linux-supervisor-scope.md`.

- 2026-12-28 (R-2AHS7, R-BB0YW, R-BQ832) The maintainer accepted a single check before conversation verification because
  no live runtime can accept client input. Work starting after that reading can be stopped without another check. See
  triage outcome `trailing-recovered-chat-restart-stop-newly.md`.

- 2026-12-28 (R-A2A3P, R-6BT3F, R-N0Z5E, R-BDDCN, R-PR742) The maintainer accepted losing the first-report marker on a
  second supervisor restart. Delete and Replace may then run without asking when Skip session confirmations is on, as
  for a refused host after restart. Restoring an older database is unsupported and does not justify a schema migration.
  See triage outcome `trailing-second-cold-supervisor-start-restored.md`.

- 2026-12-28 (R-ZHVGQ, R-N0Z5E, R-SCEC9, R-AM9XZ, R-0QQ0X) The maintainer accepted that a child permission wait can hide
  an active main Codex turn. Tracking it independently across work checks would add disproportionate complexity. See
  triage outcome `trailing-child-permission-waits-hide-active.md`.

- 2026-12-28 (R-9ANMT, R-0JKHE, R-G6YCY) The maintainer accepted losing a base selected during a build or preparation.
  Copying an unfinished snapshot from Tensorlake is unsupported, and keeping recorded snapshots after cleanup could
  leave charges the helm cannot track. See triage outcome `trailing-later-rebuild-delete-snapshot-already.md`.

- 2026-12-28 (R-AXJCJ, R-QDBET, R-5HAG9) For experimental Claude (Farhelm), the maintainer approved a small adapter
  running under the user's Node.js with the globally installed official SDK on the session host. This keeps both
  dependencies out of the desktop runtime and leaves installation to the user.

- 2026-12-28 (R-072SE, R-3CZP5, R-QHC43, R-H7VBZ) The maintainer approved showing the permission setting Codex accepts
  for the next turn. Codex 0.180.0 kept a turn override for later work without sending a settings update in a trial. The
  reply establishes acceptance. Only an actual report can establish what Codex reported about enforcement.

- 2026-12-28 (R-QHC43, R-51AQN, R-P2EH0, R-G9FHQ, R-YA7TT, R-QJB3P, R-X3YRS, R-P951M) The maintainer chose one explicit
  selection of a disclosed native permission change. Even an arrow pick needs the whole choice and warning on screen. An
  early Enter only reveals them. A second press after presentation may apply the choice. Launch consent stays separate.
  Unrestricted root reports survive clear and supervisor recovery for the run. An accepted choice or a possible bypass
  warrants a warning without becoming an observation.

- 2026-12-28 (R-9JKB8, R-G2CDR): the maintainer chose to identify an untitled original session by folder and host, and
  to have Open launcher and Dismiss act on the failed launch shown when the press began. Before, a newer failure could
  take over the notice under a held click. Source: triage outcome `trailing-shared-replace-notice-changes-target.md`.

- 2026-12-28 (R-MVW5B): the maintainer chose to keep the warning in view while a Replace question is answered, so bulk
  Restart/Replace gets the fixed summary that the 2026-12-26 decision gave bulk Delete and Stop. It also counts sessions
  that lose unsent text. Source: triage outcome `trailing-bulk-replace-warning-below-fold.md`.

- 2026-12-28 (R-22S1P, R-3J7J9): the maintainer accepted that quitting while Farhelm is behind on incoming audio can
  lose more than the last second. Every other ending except Cancel keeps audio already received. Source: triage outcome
  `trailing-interrupted-microphone-buffer-loss.md` and its planning page.

- 2026-12-28 (R-3J7J9): the maintainer chose that the recording on a session's bar stays there until the user deals with
  it. A failed upload or a late startup load could put another one under a press on Discard. This replaces showing the
  oldest first. Source: triage outcome `trailing-upload-failure-shifts-discard.md`.

- 2026-12-28 (R-4B1FS, R-T6SEX) The maintainer chose to keep restarting a waiting failed session whose row isn't listed,
  even if it was restarted and failed again meanwhile. Source: triage outcome
  `trailing-filtered-restart-forgets-run-change.md`.

- 2026-12-28 (R-7KJS4) The maintainer chose to keep closing a further tab that opens while a session in a confirmed
  batch waits for its turn. Skipping the session instead was turned down. Source: triage outcome
  `trailing-queued-replace-closes-late-tab.md`.

- 2026-12-28 (R-CEY1Z) The maintainer accepted that Restart can stop an agent it can't start again on a host where
  `systemd-run` has disappeared but the user manager still answers. Source: triage outcome
  `trailing-restart-stale-systemd-run.md`.

- 2026-12-28 (R-WP6AH, R-CR7XB, R-0HQSX, R-WCVME, R-R5MY8, R-F8PMQ, R-9H18Q, R-4B1FS, R-2PHC8, R-BTHWQ, R-0CP42,
  R-3VXG8, R-HEN3Y) The maintainer narrowed the 2026-12-26 `quit-drafts` decision in `visible-quit-warnings`. A warning
  could name a session where the user could find no unfinished work. Quit, main-window close, Restart to update and
  Replace may discard the last copy of a message without warning if only Up could bring it back. Whitespace alone
  doesn't count either. With Skip session confirmations on, Replace can then proceed on the first click if no other
  safeguard applies. A draft set aside while browsing history still counts under R-WP6AH, as does a message the session
  still offers to recover.

- 2026-12-28 (R-Z6HX9, R-47Y29) The maintainer confirmed that the menu itself can disclose the destination of a
  transcript web label. An early Enter acts once as soon as that choice and its disclosure appear. The Mac still needs
  known locality to offer loopback navigation. When the full address cannot fit, the maintainer allowed explicit Copy
  link with a warning. Ordinary copy still takes the displayed text. See plan `direct-agent-web-labels`.

- 2026-12-28 (R-Z6HX9, R-47Y29) To open a remote picker, the user had to expand the line, find the address and Cmd-click
  it. The maintainer chose to allow the click on the label once its destination has appeared in full. This supersedes
  the 2026-12-21 line toggle only for qualifying Markdown web labels. An early click reveals only the clicked address.
  The Mac loopback protections of 2026-12-22 still apply, including the refusal explanation even when that click reveals
  the address. See the maintainer's answers in plan `direct-agent-web-labels`.

- 2026-12-27 (R-K9N6P, R-3VV6W, R-GB1W8, R-AE47K) In planning `codex-context-meter` the maintainer approved one
  exception for display. The [app-server event](https://developers.openai.com/codex/app-server/#turn-events) doesn't
  promise a measure of context occupancy.
  [Codex's accounting](https://github.com/openai/codex/blob/rust-v0.180.0/codex-rs/protocol/src/protocol.rs#L2655-L2697)
  lets us use the latest call's total as a proxy. The maintainer wants instructions counted, so use the whole reported
  window without subtracting the terminal's 12,000-token allowance. The reading can lag. A
  [synthetic fill](https://github.com/openai/symphony/blob/main/elixir/docs/token_accounting.md#context-window) can give
  just the increment, so clear the reading when the breakdown can't establish a normal call. Keep a valid reading
  through supervisor updates when it fits. Never use it for permissions, billing, selection, dispatch or any automated
  decision.
- 2026-12-28 (R-2743Q) The maintainer accepted the council's confident recommendations for `settings-consent`. Selecting
  text about a charge or a permission should never authorize it. For every switch that saves at once in Settings or Host
  settings, only the switch and its short label take clicks. The explanation stays selectable. An intentional click
  needs no extra confirmation. See `product-council/decisions/2026-12-28-settings-consent-review.md`.
- 2026-12-28 (R-YPHS5) A command template can leave focus on the Agent tab while the user sees Command. The maintainer
  chose a separate launch press whenever Enter switches tabs in either direction, even for a safe choice or on a host
  that skips the YOLO question. See `launcher-choices-and-undo`.
- 2026-12-28 (R-WP6AH) The maintainer extended the December 26 exit warning to edited first messages in the launcher.
  The launcher can hold the only copy while a launch is pending or after the user dismisses a failure notice. Count each
  message once and leave untouched template drafts out. The maintainer accepted that the warning can appear just before
  a successful launch so quitting needn't wait for a reply. See plan `launcher-draft-exit-warning`.
- 2026-12-28 (R-MA7AJ) The maintainer confirmed that a later template or `--cwd` can replace a checkout with an existing
  folder for `spawn`. The helper can edit shared files there. When approval is needed the card shows the resulting
  folder without a separate warning. See the review of agent-command-guidance in `efforts/user-experience-tweaks.md`.

- 2026-12-28 (R-3J7J9): the maintainer chose that a first failed save brings a hidden notice back, because the user hid
  one that said the recording was saved. Source: triage outcome `trailing-dismissed-save-failure.md`.

- 2026-12-28 (R-3J7J9, R-6V6DF) The maintainer's TODO in `guard-recording-send` supersedes the exception accepted on
  2026-12-26. Either Send or Cancel can appear under the pointer after Continue. The second click must leave the
  recording running even if the microphone is still opening.

- 2026-12-27 (R-HEH9R, R-KWAT6) A remote agent's localhost preview can open an unrelated program on the user's computer.
  The maintainer confirmed item 21 of `rules-terminal-and-agents` after the council's first recommendation. For a remote
  loopback link with a nonzero effective port awaiting approval on Linux, name the host and port, explain where the link
  opens and offer only Open and Deny. Opening one preview should not grant ongoing access.

- 2026-12-28 (R-8DCBW, R-3Q5QY, R-N66ZJ, R-H223C) The maintainer settled the open question about title bars during
  dialogs. Moving a window to read what it covers should not require closing a dialog or losing a draft. Title-bar
  presses leave the quick switcher and Keyboard shortcuts open.

- 2026-12-28 (R-2D97P) A host can keep an old image for cleanup after a recipe switches to a base that cannot run in a
  container. The maintainer asked that the launcher show the current incompatibility before the image's history.

- 2026-12-28 (R-EYQVX) The maintainer refined the December 24 and 27 decisions in `launcher-choices-and-undo`. Typing
  `farhelm` could select an unrelated recent project solely because the agent’s name ended in “(Farhelm)”. Require a
  usable match beyond that suffix for recent setups to win, and highlight the first such setup in the existing order. A
  matching folder can still change the destination.

- 2026-12-27 (R-EYQVX, R-PZ31S) The exception to the December 24 ranking decision is a fixed folder. Typing `farhelm`
  and pressing Enter could pick a folder the launcher would immediately refuse. A recent setup can still fill a draft
  for a new sandbox or container because it brings its own destination. In Replace with and Restart with, the original
  destination stays put, so no setup can fill the draft. The advice to type a path when the folder history can't be read
  also assumes the user can change the folder. See plan `rank-usable-launcher-results`.

- 2026-12-27 (R-99RQA) The maintainer asked that Mac lock refusals distinguish removing the app from removing its
  Terminal command. A different installation's link or a wrapper can occupy the same path.

- 2026-12-27 (R-NHE74, R-W8J6F) The maintainer approved Escape and the Mac's Cmd+W for closing Open-Source Notices
  without adding a Window menu command or changing what Cmd+W does in the main window.

- 2026-12-26 (R-94YRK, R-9BG71, R-MSEN9, R-N0VYH, R-CR7XB, R-0CP42, R-BTHWQ, R-4MQ7F) A session without extra tabs can
  still have work to lose. The maintainer chose one question before Stop or Stop and suspend ends a working agent or a
  live shell, even in a batch. An agent can start working after the click, so the maintainer also chose to check again
  on the host and refuse a Stop that lacks consent for work. Skip session confirmations gives Stop that consent without
  waiving any other guard. Restart keeps its own rule. See `stop-ends-working-agent-without-question.md` in #6855 and
  plan `confirm-stop-work`.

- 2026-12-26 (R-48MNQ, R-JARWN, R-W8BNX, R-GRV1B, R-F20D9, R-YP71A, R-HVSQB) A working machine can refuse one session.
  When it says waiting cannot help, explain why and what can help without a spinner or a promise of reconnection. Keep
  existing retries so a repair can take effect, including when Farhelm keeps checking an unsafe folder. Older hosts can
  give a reason without saying whether waiting can help. The maintainer adopted recommendation 2 in
  `product-council/decisions/2026-12-26-hosts-reconnect-with-reasons-review.md`.

- 2026-12-26 (R-WP6AH, R-YC4WY, R-R5MY8, R-CR7XB, R-0CP42, R-BTHWQ, R-9H18Q, R-2PHC8, R-3VXG8, R-4B1FS, R-HEN3Y)
  Sessions keep running across an app update, but the desktop can hold the only copy of unfinished input. The maintainer
  chose one cancellable warning naming the sessions before Quit, main-window close or Restart to update, keeping drafts
  and partial answers in memory only. The warning covers failed or uncertain messages recoverable only in the app. This
  extends the draft warning on Replace to those messages even with Skip on. The 2026-09-07 decision to interrupt
  transfers promptly still applies once the user proceeds. See `restart-to-update-drops-unsent-prompts.md` in #6855 and
  plan `quit-drafts`.

- 2026-12-26 (R-N40W8, R-YC4WY, R-ATSYP) Saving a partial answer still interrupted the user if a permission request put
  the form away mid-sentence. The maintainer chose to leave the form in place and let the user Tab to the request.
  Escape there or answering returns to the same field if it still belongs to the active form. See
  `permission-interrupts-form-answer.md` in #6855.

- 2026-12-26 (R-N40W8) A message objecting to a command can still be queued when the user presses Enter again. The 400
  ms pause only caught a quick second press. The maintainer chose to keep Enter in chat from answering at all. Tab
  focuses the answers with none selected, and Enter there requires a deliberate arrow choice. Direct shortcuts stay
  available. See `second-enter-approves-permission-request.md` in #6855.

- 2026-12-27 (R-GGZXH, R-X7A0R, R-ANTM3, R-CYK8Y, R-26DT9, R-E7RV8, R-0QJFB, R-AP3N5, R-83YSA, R-C8CGS, R-HMFAM) In plan
  `direct-agent-codex` the maintainer chose a separate experimental Codex (Farhelm) launch so existing Codex choices and
  model inference still open the terminal. The two share one folder trust setting. Both Settings pages and the approval
  card explain why leaving the choice to Codex can affect later sessions (R-ZED3J).

- 2026-12-27 (R-ZHVGQ, R-9BG71, R-2AHS7, R-6S5D7, R-V600X, R-CRBR1, R-AM9XZ, R-0QQ0X, R-N0VYH, R-HXPNJ) In decision 3 of
  plan `direct-agent-codex` the maintainer chose to keep Waiting visible while protecting confirmed work behind the
  question. Restart asks when a subagent or a command that outlived its turn is known to be working. A gap in reports
  alone doesn't warrant that question, but it does keep a billed sandbox from suspending automatically. Stop and suspend
  can discount work it will stop. The activity check still asks about uncertainty.

- 2026-12-27 (R-YC4WY, R-N40W8, R-ATSYP, R-QHC43, R-Y35VV, R-27FD6, R-E7RV8, R-ADNGT, R-D2MYX) A question can arrive
  while Codex keeps working. The maintainer chose to leave the editor, dictation and alerts alone for a nonblocking
  form. A linked child's permission request needs attention but doesn't hold messages to the main agent. Codex can ask
  for connector consent through the same form as an ordinary question, so the user has to choose and then submit after
  seeing the whole request. See decision 7 in plan `direct-agent-codex`.

- 2026-12-27 (R-93YG7, R-D5TWK, R-9BG71, R-MSEN9, R-HXPNJ, R-ZHVGQ, R-2AHS7, R-W0R12, R-2DFP2, R-YNKQ8, R-4PAGG,
  R-4B1FS, R-CH7N8, R-PQBQ7, R-KWAT6, R-M77NW, R-050NV) The one-click Restart decision for interrupted sessions assumed
  there was no work to stop. Codex can start work and spend money on a saved goal before the user sends a message. The
  maintainer chose a separate question for an active or unknown goal, even on the interrupted card, with confirmations
  skipped or with standing command permissions. A batch leaves the session alone. See decision 2 in plan
  `direct-agent-codex`.

- 2026-12-27 (R-FWH6F, R-BPTZ2, R-QHC43, R-S249S) Codex can open a thread before saving it. The maintainer chose to
  withhold Restart until the new root is confirmed so a reboot cannot reopen the old one. A background command such as a
  development server can outlive the conversation. The maintainer chose to warn about it on `/clear` and leave it
  running. See decisions 6 and 11 in plan `direct-agent-codex`.

- 2026-12-27 (R-ATSYP, R-QHC43, R-H7VBZ) The maintainer chose Enter to steer Codex (Farhelm) without restarting the turn
  or its clock. Queue waits for a new turn. That distinction matters if the old turn ends before the message reaches
  Codex. A steer can come back even after a write. A pending model or effort change waits for a new turn too, since
  Codex takes those settings only when starting one. See plan `direct-agent-codex` and the Codex section of
  `efforts/direct-agent-experience.md`.

- 2026-12-27 (R-072SE, R-X3YRS, R-ANJE2, R-035YF, R-WZ1M0, R-ZWYMS, R-3XDE5, R-S249S) The maintainer chose automatic
  review for Guarded Codex (Farhelm), with human review conditional on being able to show the full permissions and
  decisions. A switch to unrestricted access ends the protocol run because interrupting a turn alone cannot establish
  containment. Codex reintroduces developer instructions at compaction, so the maintainer chose to append to the
  effective value despite the copy in the thread's history. Opening a thread doesn't prove Codex has saved it. The
  maintainer chose to withdraw the old Restart target before showing a new conversation and accepted that even a
  confirmed thread might not yet be on disk. See decisions 4–6 in plan `direct-agent-codex`.

- 2026-12-27 (R-P2FZ3, R-Z2PG9, R-3WY57, R-Z6HX9, R-PW8TS) Codex can correct or withhold a reply after streaming a
  preview. Plan `direct-agent-codex` gives each reply and thought its own identity across updates and reattachment so
  the pane can retire the right text, links and table measurements. This removes the reason for the 2026-12-24 exception
  for thought folds. A cut can change a thought's position without changing which thought the user opened.

- 2026-12-27 (R-ZED3J, R-3WWNF, R-HMFAM, R-JQ5EK, R-04E0J) The maintainer chose to let Codex (Farhelm) use the
  destination's existing sign-in. The app-server guide allows continued use by local or open-source apps but leaves the
  case of a new local app unclear. With the trust switch off, the maintainer chose to let Codex save trust for a project
  with no recorded choice. Forcing an untrusted override would also suppress settings in projects the user already
  trusts. Source: the two answers in plan `direct-agent-codex`.

- 2026-12-26 (R-4B1FS, R-CH7N8) A missing conversation can cost a session its Resume offer even after the file returns.
  The maintainer chose to apply the ordinary replacement question and Skip rules to the next press. The first refusal
  gives no permission to start over. See `repeated-restart-replace-deletes-refused-session.md` in #6855.

- 2026-12-26 (R-1ZYR9, R-P62NG, R-VR614, R-EA1D2) The maintainer chose to let users copy the first message after a
  failed start. Acceptance can close the launcher before the agent ever sees the text. Keep it in desktop memory and
  warn when delivery is uncertain. See the triage decision for `undelivered-initial-prompt-lost.md` in #6855.

- 2026-12-26 (R-N40W8, R-ATSYP) A user starting a message with `a` could grant permission instead. The maintainer chose
  Tab to move from typing to answering and Escape to return without acting on the request or stopping the agent. Option
  or Alt plus a digit still answers from chat. See `first-letter-answers-permission-request.md` in #6855.

- 2026-12-26 (R-48MNQ, R-PSX9S, R-GRV1B, R-NVPBC) The maintainer adopted recommendation 1 in
  `product-council/decisions/2026-12-26-hosts-reconnect-with-reasons-review.md`. A fast reconnect can hide the card
  before anyone sees it. Keep a separate warning about terminal input because sending a command again could run it
  twice.

- 2026-12-26 (R-DMFXM) The maintainer adopted recommendation 1 in
  `product-council/decisions/2026-12-26-hosts-reconnect-with-reasons-review.md`. Refuse a terminal paste over 8 MiB
  before sending a prefix the user could accidentally run. Offer file upload and leave the choice to the user.

- 2026-12-26 (R-MSEN9, R-FHFW5, R-A24HN) The maintainer confirmed that Delete and Replace may remove the session's
  temporary prompt copies without a separate warning or recovery offer. Keeping checkout files does not preserve those
  copies. Source: triage outcome `delete-question-omits-attached-files.md`.

- 2026-12-26 (R-ATSYP) The maintainer chose to keep the last observed waiting messages until the user quits. A host
  reboot can lose the queue without proving that any particular message went unsent. Let the user copy the text and
  decide whether to send it again. A crash can still lose the copy.

- 2026-12-26 (R-CR7XB, R-0CP42, R-BTHWQ, R-3VXG8, R-9H18Q, R-4B1FS, R-0HQSX, R-2PHC8) Restart keeps the same session,
  but Replace leaves its draft behind. The maintainer chose to keep the text available to copy until the user quits and
  to warn even with Skip on. This adds draft loss to the existing exceptions for open tabs and permanently lost status.
  See `unsent-draft-vanishes-when-agent-ends.md` in #6855 and the `ended-drafts` plan.

- 2026-12-26 (R-RXA7R, R-94YRK, R-MMYJW, R-2VP7A) The maintainer chose to use the click that raises a Mac window only to
  activate it. Otherwise a click over Stop could end work without a question. See triage outcome
  `window-raising-click-presses-stop.md`.

- 2026-12-26 (R-1SFYJ, R-APRGK) The maintainer chose to keep typing inside a template sequence after an unexpected key.
  A keypad digit or arrow could otherwise send the next Enter to an agent waiting for permission. See the triage outcome
  for `stray-key-hands-sequence-to-agent.md` in #6855.

- 2026-12-26 (R-0BN45, R-1G35Z, R-7BF1B) The maintainer chose to preserve the full-screen display left by a crashed
  agent. The agent can no longer redraw lost rows or columns. Keep the original dimensions and scroll the view when the
  frame no longer fits. Restart still loses that frame. See triage outcome `resize-cuts-ended-agents-screen.md` in
  #6855.

- 2026-12-26 (R-ATSYP, R-QHC43) A reconnect can erase the only evidence that a chat action was refused or never reached
  the host. The maintainer chose a separate note that survives switching chats, including for a setting still waiting
  during a turn. The app never retries an interrupted action. From plan `chat-reconnect-and-reload-warnings`.

- 2026-12-26 (R-CR7XB, R-0CP42, R-453WA, R-X3S14) The maintainer decided that on macOS and Linux, even with Skip session
  confirmations on, the close-tab shortcut asks once as the very next input after a shown shell tab disappears on its
  own and reveals another shell tab. A close through Farhelm's shortcut or close button does not trigger that question.
  Clicks on the close button stay unasked. The Mac's question before Delete stands. See plan
  `shell-tab-numbers-guard-and-wording`, entry A.

- 2026-12-26 (R-W9PAV, R-PHXYW, R-S4T8H, R-06A3M) The maintainer asked that failed Close and Stop messages name the tab
  as the user sees it, say who retries when known, and suggest waiting, a newer Farhelm, Delete or Restart only where
  that works. The main tab's help describes the recovery card while it stands there. This replaces the Close advice in
  the 2026-12-24 R-06A3M entry except for a damaged record, and the R-W9PAV summary approved that day. The retry and
  window notice rules stand. See plan `shell-tab-numbers-guard-and-wording`, entry B.

- 2026-12-26 (R-PEVNX) The maintainer chose the number after the highest shell tab number in use, counting from 1 again
  when none remain. Filling gaps would put Terminal 1 to the right of Terminal 3. A separate counter would need a
  database change. Tabs already open at the update can still change names. See plan
  `shell-tab-numbers-guard-and-wording`, entry C.
- 2026-12-26 (R-2805S, R-GQ2XD) An open terminal tab close question also closes, unanswered, when the tab's shown name
  changes, since "Close Terminal 2?" could otherwise come to name another tab. See the `TODO.md` entry "Give shell tabs
  stable lifetime numbers and guard open close questions against renumbering" and approval of plan
  `shell-tab-numbers-guard-and-wording`.

- 2026-12-26 (R-YPHS5, R-FD7CR) The maintainer decided that a single Enter must never launch in YOLO while the user
  still sees Guarded. The host's choice to skip the YOLO question stands. The launcher gives the user a chance to see
  the change first. See triage outcome `enter-launches-yolo-past-warning.md`.

- 2026-12-26 (R-XEDC6, R-WYGMZ, R-XV11R, R-T55JR) The maintainer chose to explain in existing help that ending a shared
  tmux server can cost work from another login. Keep cleanup and confirmation behavior unchanged. Source was the
  decision on `tab-end-kills-users-tmux-server.md` in #6855.

- 2026-12-26 (R-4B1FS, R-CH7N8, R-9H18Q, R-CR7XB, R-BTHWQ, R-MVW5B) The maintainer chose one question before replacing
  any marked sessions, including ended sessions with no tabs. This extends the 2026-12-24 decision on tabs. Skip session
  confirmations still cannot waive the question for open tabs or permanently lost status. Source was the decision on
  `restart-replace-discards-sessions-unasked.md` in #6855.

- 2026-12-26 (R-6KW0W, R-80P3Q, R-3N6VC, R-E2PP7, R-MC1DX, R-A24HN) The maintainer confirmed that prompt attachments
  save the user the trouble of making temporary files. Even a local drop supplies a copy so edits leave the original
  alone. This calls for no extra warning, label or Save control. Undelivered recordings keep their separate recovery
  guarantee. Source: triage outcome `local-file-drop-gives-copy.md`.

- 2026-12-26 (R-YNKQ8, R-HHRNV) With Mac Keyboard navigation off, Tab could leave Delete selected when the user meant to
  cancel. The maintainer chose to let Tab move between answers to destructive questions and keep the existing initial
  focus in the triage outcome for `mac-tab-keeps-delete-chosen.md`.

- 2026-12-26 (R-G2CDR, R-NJ651, R-HMNHB): The maintainer chose to keep typing inside a refused template shortcut through
  Enter or Escape. A name and Enter meant for a new session could answer the current agent's permission request. See
  `refused-sequence-typing-reaches-agent.md` in the triage archive.

- 2026-12-26 (R-YQCPT, R-C4JRZ, R-FFS9P, R-VBXRE, R-DSP39) The maintainer adopted Q1 and Q7 of
  `product-council/decisions/2026-12-26-direct-composer-keys-review.md`. Pasting a hidden character into a wrapper
  prefix used to lock the whole field. Clear then cost the user everything already typed. The launcher now treats the
  prefix like the initial prompt. A template loads a fresh value even when its text matches an earlier edit, so a loaded
  value with hidden characters gets the same protection with or without an intervening Clear. In the launcher and
  template editor, spelling out a paste belongs to the paste itself. Otherwise Undo can lose the selection the paste
  replaced and every earlier edit. The accepted exceptions are delayed pastes from another program on Wayland and rare
  edits other than pastes that expose a hidden character.

- 2026-12-26 (R-VH2PB): The maintainer kept the hook files because another installation may share them. Older commands
  gain the guard when an updated supervisor successfully refreshes the files before an opted-in start. The
  [Grok Build guide](https://github.com/xai-org/grok-build/blob/2bdd1d6a6369de0e8c68132ea4539e9abd9e14a8/crates/codegen/xai-grok-pager/docs/custom-hooks.md)
  specifies `sh -c` for commands with shell syntax, including ours.
  [Antigravity](https://antigravity.google/docs/hooks/?tab=cli) specifies `sh` on Linux and macOS. This means the guard
  can use POSIX syntax regardless of the login shell. Versions present at the documentation check on this date were Grok
  Build 2.0.15 (public 1.0.106) and Antigravity 1.6.4. No live hook was run. Source: Q1 of
  `product-council/decisions/2026-12-26-host-uninstall-is-complete-review.md`.

- 2026-12-26 (R-X4HJ6) The maintainer adopted items 2, 3 and 5 of
  `product-council/decisions/2026-12-26-app-starts-and-explains-review.md`, "Decision". A duplicate built-in entry must
  leave Hosts reachable so the user can remove the extra SSH entry and retry. The rule and release note must say when
  the app opens and when it offers Take over. On incompatible protocols, identify the older side and the last known
  other Farhelm if available, warn about disconnecting it and give recovery steps without rebooting. The
  `startup-duplicate-and-version-recovery` plan chose item 3's fallback of keeping that advice in the startup refusal.
  Opening the window on incompatible protocols was tentative.

- 2026-12-26 (R-T6ZEB, R-5M9VZ) A moved Mac release can silently miss every update. Warn on opening it and explain where
  to keep the app at installation. The maintainer adopted recommendation 4 in
  `product-council/decisions/2026-12-26-app-updates-keep-choices-review.md`.

- 2026-12-26 (R-G6YCY, R-0JKHE) The maintainer adopted Q2 and Q3 in
  `product-council/decisions/2026-12-26-replaced-key-keeps-sandboxes-review.md`. Delete could remove a paid snapshot
  before asking whether to forget an old build machine. Cancel keeps usable snapshots, so Delete must check them without
  deleting them before it asks. An ordinary failure keeps surviving snapshots in use. The next build must leave those
  alone when it retries cleanup.

- 2026-12-26 (R-6VHWT, R-QSGV2) The maintainer adopted Q2 of the `keyboards-type-their-letters` council review.
  Switching windows with Command down must neither open the microphone nor send unfinished speech. Even someone
  deliberately holding the shortcut before returning has to release all modifiers and press again. This relies on macOS
  reporting the current flags as the window becomes active.

- 2026-12-26 (R-SQ526) In `delete-empty-tensorlake-without-key`, the maintainer relaxed the 2026-12-24 key requirement
  only for entries with neither a sandbox ID nor an outstanding create. After a definite refusal, clearing the key could
  strand the entry and block recipe deletion even though Delete had no reason to contact Tensorlake. Hosts warns the
  user to check for leftovers because a crash or an older version can lose both records.

- 2026-12-26 (R-697Z8): The maintainer chose to warn that the Mac uninstall process list can include programs keeping
  sessions alive. Quitting a listed program can end a session without freeing the lock. Source: triage outcome
  `uninstall-lsof-lists-harmless-sessions.md`.

- 2026-12-26 (R-ZHVGQ, R-CH7N8) The maintainer chose to explain in existing help which background jobs Restart can end,
  including after the agent exits. Keep cleanup and confirmation conditions unchanged. Source was the decision on
  `restart-kills-background-jobs-unannounced.md` in #6855.

- 2026-12-26 (R-X6VMT, R-1TMAS, R-91B8Y) The maintainer chose to explain in New terminal help that exiting the shell can
  end even detached jobs. Keep the existing cleanup and silent exit without adding a question.

- 2026-12-26 (R-2PHC8) The maintainer chose to explain conversation loss in Replace with. Even after the program and all
  tabs have closed, Restart can still bring back the conversation. The warning covers losing that link in Farhelm
  without claiming anything about recovery elsewhere. This follows the triage outcome
  `replace-with-omits-conversation-loss.md`.

- 2026-12-26 (R-QRFJF, R-A4C2C, R-457RG) The maintainer chose a **Cached repositories** card below the ready-checkout
  switch, with one line of explanation and one **Clear cache** button per ordinary host. Each row shows progress and the
  result. A busy button keeps focus. An offline host shows its state with the button disabled. The card has no sizes,
  Refresh or confirmation. The switch help names both copies, explains the prompt discard of ready checkouts on
  connected hosts and gives the 30-day expiry for unused copies. This is the layout and help agreed in the
  `ready-checkout-and-cache-follow-ups` plan, “Decisions from the maintainer”.

- 2026-12-26 (R-HVZFM, R-3GKXF, R-YNKQ8, R-4PAGG) A single press on a Trash row could permanently delete the only copy
  of uncommitted or unpushed work. In the triage outcome for `trash-row-delete-asks-nothing.md`, the maintainer chose to
  name the checkout, warn of the loss and start on Cancel for Delete and Retry. Delete all keeps its default. The bell's
  Retry now deletes the same checkout, so it asks the same question (R-8P5AM, R-20W3N).

- 2026-12-26 (R-5YFKT, R-D49ES, R-JM5AR, R-C17C9) The maintainer chose to keep replacement on import and warn about the
  loss. Even a file exported on the same machine can bring back the same hosts without their session groups, pins and
  pin order, mutes, read marks or recent folders. Groups left empty disappear. Export help must explain what the file
  leaves out. Source is the triage outcome for `import-erases-remote-session-groups.md` in plan `import-losses`.

- 2026-12-26 (R-VDHBP, R-NEN0F, R-NQMYN) The maintainer chose to ask before adopting a changed identity wherever the
  user starts. A recycled address can leave jobs running on the old machine even as their listings disappear here.
  Explain both outcomes and the settings that reset, so the user can back out and correct a wrong SSH address. Source:
  triage outcome `adopt-drops-sessions-without-asking.md`, plan `confirm-adopt`.

- 2026-12-26 (R-T95MM, R-QXX9C) The maintainer chose to ask before Take over from every entry point and explain which
  credentials the new installation replaces or removes. The host menu used to act immediately, and the Add host question
  left out the risk of losing the last copies. On the local host both removals remain best effort. Source is the triage
  outcome `take-over-deletes-delivered-credentials.md`.

- 2026-12-26 (R-6VHWT, R-3J7J9, R-MC1DX, R-D30DP, R-27FD6) A stray tap can start recording while the user moves on to
  another app. In #6855 the maintainer chose to keep the audio on this computer when the ten minutes run out. Only a
  deliberate Send or stop-and-send gesture may start an upload.

- 2026-12-26 (R-8SJ0X) The maintainer agreed with `product-council/decisions/2026-12-26-mixed-endpoints.md`. A shell
  startup file that sets only the URL could pair a different server with the selected token. For managed Claude Code
  starts and restarts, reapply both values together after shell startup. Warn about remaining conflicts without refusing
  the launch. Leave manual terminal commands alone.

- 2027-01-02 (R-8E0C9, R-V4P1S, R-Z6GFB, R-5NHH8, R-7KJS4, R-F9MX6, R-M0DN7, R-Q43TG, R-KAMR0) The 2026-12-26 decision
  discarded early typing and ruled out sending it later (triage outcome `typing-after-new-terminal-goes-to-agent.md`).
  In the plan `type-ahead-in-new-tab` the maintainer reversed both for a newly opened tab. The app still selects the tab
  immediately and keeps no editable draft. The maintainer chose to send the command even after a switch to another tab
  of the same session, accepting that delivery can clear a newer alert or blocked mark. Once the host confirms the open
  there's no limit on the wait. If the tab is never listed, nothing says the command is still waiting behind another
  tab. A notice reports typing discarded out of sight.

  Opening another session calls the command off so it won't start in a session the user has left. A command mustn't
  start under a question that didn't count it or in a session the user agreed to end. So any of Farhelm's questions on
  screen at delivery discards the typing, as does starting a Stop, Delete or Replace of the session in this window. One
  requested by an agent doesn't discard it because the window isn't told when it starts.

- 2026-12-26 (R-7KJS4, R-8E0C9, R-V4P1S, R-5NHH8) A command typed right after New terminal could answer an agent
  permission request. In #6855 the maintainer chose to select the opening tab immediately and discard early typing with
  an explanation. A failed open keeps the keyboard until the user dismisses the error or moves away.

- 2026-12-26 (R-PQ18N, R-AGMPB) A sandbox that looks abandoned on one computer may still be in use on another. The
  maintainer chose to repeat the origin and last known state in the Delete question if straightforward. The existing tag
  can indicate another helm without naming a computer. Source: triage outcome
  `delete-question-hides-other-computers-sandbox.md`, plan `sandbox-origin`.
- 2026-12-26 (R-KXZG3, R-1Q9ZE, R-1S5V7) The maintainer chose a content budget so narrowing a window no longer discards
  older output. Very long lines can leave room for fewer than 10,000 lines. The landing monitor approved applying the
  same limit to existing terminals on upgrade with a loss notice. Source: triage outcome
  `narrowing-window-deletes-old-history.md` and the Decisions in plan `resize-history`.
- 2026-12-25 (R-2P4J5, R-3J7J9, R-D30DP, R-27FD6, R-MC1DX) The maintainer adopted the council's reserved recommendation
  in `product-council/decisions/2026-12-25-keep-dictated-speech-review.md`. This narrows the 2026-12-24 decision “Only
  Escape, Cancel or Discard throws speech away.” After Continue or a microphone choice that resumes recording, Escape
  and Cancel take back just the new part. The old recording is back with a fresh notice and the same host copy or
  warning about a possible second copy. Discard still deletes the whole recording.

- 2026-12-26 (R-Q0PSB, R-J5RH7) The maintainer chose to explain what a lasting grant covers, and where to turn it off,
  before the user chooses Always allow. A request to rename one session could otherwise give agents lasting control of
  sessions on every host and of launch templates without saying so. The permissions themselves did not change. Source:
  triage outcome `always-allow-hides-fleet-reach.md`.

- 2026-12-26 (R-3J7J9) Quitting right after Discard or delivery could bring the recording back as unsent. Quit waits for
  local deletions, within the 200 ms GPUI allows. A failed or slow deletion can still leave a recording for the next
  start. This follows the council's recommendation in
  `product-council/decisions/2026-12-25-keep-dictated-speech-review.md` and the maintainer's approval of the
  `dictation-kept-recording-follow-ups` plan.

- 2026-12-26 (R-7SXR6) The maintainer chose to explain in Stop turn's help and the cancellation message that cancelling
  an Antigravity (Farhelm) turn can also end commands started in earlier turns. Keep cleanup unchanged and add no
  question. Source: triage outcome `stopping-turn-ends-background-commands-unsaid.md`.

- 2026-12-26 (R-3J7J9, R-EF4P7) A failed save puts the recording at risk if Farhelm quits, but Send still has everything
  in memory. Only a later start warns about possibly missing audio. Continuing can't restore it. This follows the
  council's recommendation in `product-council/decisions/2026-12-25-keep-dictated-speech-review.md` and the maintainer's
  approval of the `dictation-kept-recording-follow-ups` plan.

- 2026-12-26 (R-3J7J9, R-6V6DF) Another recording can take the first one's place between clicks. Only the first click
  acts on a kept recording, so Discard can still act at once. The plan left out the live recording's own Send, so a
  double-click on Continue can still reach it. Hide notice sits apart from Discard because it leaves the recording in
  its session. This follows the council's recommendation in
  `product-council/decisions/2026-12-25-keep-dictated-speech-review.md` and the maintainer's approval of the
  `dictation-kept-recording-follow-ups` plan.

- 2026-12-26 (R-PPJJJ, R-3J7J9) Choosing a microphone in Settings or the session bar can be about the next prompt. After
  a microphone problem, only the kept recording's own Mic menu or Continue starts recording again. This follows the
  council's recommendation in `product-council/decisions/2026-12-25-keep-dictated-speech-review.md` and the maintainer's
  approval of the `dictation-kept-recording-follow-ups` plan.

- 2026-12-26 (R-9XT34, R-TQH4R, R-XWERQ, R-QVCRM) The maintainer kept the background download notices agreed on
  2026-12-24. Results the user may have missed without a notice wait in Downloads. They survive a reconnect, extending
  the reset decision of 2026-11-12. The mockup shows the final saved name or the failed file and reason, with a red
  badge for waiting failures. The maintainer declined both replacing notices and keeping only running downloads while
  pausing the fade in an inactive window.

- 2026-12-26 (R-G2CDR, R-2PHC8) The maintainer approved keeping a reopened launcher's confirmation while another launch
  is busy. Previously an answer could dismiss the question without launching. Launch itself submits anew only once the
  other launch ends. Source: plan `menu-escape-focus-and-waiting-forms`, TODO `pf-020`.

- 2026-12-26 (R-Q8HQG) The maintainer chose to show the wait message beside the confirmation on a refused Launch press.
  Otherwise the question would hide why the press did nothing. Source: plan `menu-escape-focus-and-waiting-forms`, TODO
  `pf-020`.

- 2026-12-26 (R-7SXR6, R-P2FZ3, R-3WY57) The maintainer authorized this change when planning
  `chat-malformed-requests-and-transcript` for the TODO "Report overtaken turns truthfully in the chat view". Farhelm
  reports the turn a newer prompt overtook as overtaken. Its work keeps plain counts and no completion time, and tools
  still running from it stay active. This supersedes "as finished" in the wording approved on 2026-12-10 and the part of
  the 2026-12-24 decision on `Turn complete` that left the stream unchanged. The row still goes whenever a prompt comes
  right after the turn, which also keeps conversations saved before this change from showing it falsely.

- 2026-12-26 (R-4WQD3) Finding an agent dead on return says nothing about when it last worked. Keep the saved time for
  interrupted work and count a new turn as soon as a prompt starts or splits one. This follows the away-death and
  turn-start TODOs (pf-109, pf-111) and `quick-answer-never-marked-unread.md` in the
  `session-activity-and-status-follow-ups` plan.

- 2026-12-26 (R-4WQD3, R-5SAXR) The maintainer chose to keep Running during every Restart but exclude startup from
  activity and the turn finished sound. Otherwise restarting old conversations could make them all look unread and sound
  as though they had just answered. This follows the restart TODO (pf-108) and `restart-startup-marks-session-unread.md`
  in the `session-activity-and-status-follow-ups` plan.

- 2026-12-26 (R-H041Z, R-T1YQK) The maintainer approved ending the redraw window on keyboard or paste input. A command
  typed just after opening an idle shell could otherwise finish before Farhelm counted screen changes again. This is the
  post-resize activity TODO (pf-107) in the `session-activity-and-status-follow-ups` plan, following
  `viewer-resize-counts-as-agent-activity.md`.

- 2026-12-26 (R-39HEM, R-NQMYN, R-NEN0F, R-QPEP8) The maintainer authorized these changes with the
  `host-setup-update-and-uninstall-follow-ups` plan. Adopt ends the automatic-update pause from a failed uninstall of
  the old installation. When the user's Update finds a changed identity, or Setup or Update finds another owner, Farhelm
  asks the connection to check too, so Hosts can offer Adopt or Take over without a Retry. It leaves sign-in waits
  alone.

- 2026-12-26 (R-V0PFN, R-QPEP8, R-HZP4G) The maintainer authorized the spec changes in
  `host-setup-update-and-uninstall-follow-ups`. Add host and rerunning a failed setup now check the installed version
  like Update when no supervisor answers. That check prevents a downgrade. It leaves the upgrade floor and the accepted
  gap in checking ownership unchanged.

- 2026-12-26 (R-ESEV3) In `tensorlake-snapshot-and-setup-follow-ups` (D3), the maintainer chose to direct users
  launching on a stopped container whose setup failed to delete it in Hosts and start a new one. Hosts can't run setup
  again for a container (R-45WQF).
- 2026-12-26 (R-9ANMT, R-ZT96Z, R-ZK4YA, R-0JKHE, R-TE2SD, R-G6YCY, R-NEGBF) In
  `tensorlake-snapshot-and-setup-follow-ups`, the maintainer chose to protect a recipe's base even during builder and
  preparer cleanup. A save that comes too late to prevent deletion is refused while the helm remembers the deletion. The
  maintainer accepted two gaps. A configuration import can race a leftover's deletion. A build that records its snapshot
  after a recipe has chosen it as a base can leave that base subject to later deletion.

- 2026-12-26 (R-43XN2, R-9E7MH, R-505C2, R-DVF7R, R-TSDZ2) The maintainer approved extending the 2026-10-10 decision
  about recent setups to unused SSH container hosts with no recorded Farhelm identity. Previously such a host "has no
  identity to adopt, so its templates keep naming its entry". When a check finds a different machine or account at the
  saved address, the templates are now disabled and the recent setups and last-used host forgotten. The 2026-10-21
  acceptance of overwrites of agent and command-line edits extends to an earlier draft's Save or Undo restoring that
  host. Source: plan `container-host-and-lifecycle-follow-ups`.
- 2026-12-26 (R-CC2S1) The maintainer approved extending the 2026-12-22 import decision to container templates. An SSH
  host stripped of its identity for matching this computer could otherwise send a template's launch to the next machine
  answering at that address. Source: plan `container-host-and-lifecycle-follow-ups`.

- 2026-12-26 (R-5YFKT, R-NS0X3, R-MBG7X, R-2805S) A failed export that nobody has seen keeps Settings open, whether the
  user closes, discards or saves. The other edits are still discarded or saved. Until then only a failure met by a
  waiting close was shown, and it could be missed. A notice outside Settings was considered and left out, because
  Settings already waits for a running export. Failed import checks keep their old behavior. Because Discard can now
  leave Settings open, R-2805S says which open questions go with the discarded edits. From plan
  `config-transfer-follow-ups`, following the review of plan `config-transfer-is-safe`.

- 2026-12-26 (R-CC2S1, R-818J3): The import refusal over this machine's changed or duplicate identity now outlasts a
  failed Retry and ends only when the host connects or its new identity is adopted. It does not outlast a restart. A
  report from a host on another protocol version does not start it (R-NEN0F). The maintainer authorized the change with
  the plan. Source: plan `config-transfer-follow-ups`.

- 2026-12-26 (R-4NRBB, R-M10FN, R-SH24Q) The maintainer extended the 2026-12-24 decisions to Mac drives that keep the
  download mark in a companion file even if they support hard links. This supersedes the executor's reading of
  2026-12-25. Reserving the name there too accepts the same risk of losing a concurrent write or leaving an empty file
  after a crash. The save checks the mark after the rename and removes the file if it can't confirm the mark. A drive
  that loses the mark can expose the contents unmarked until then, and a crash or force-quit can leave them that way.
  The maintainer confirmed this in the `file-transfer-errors-and-banners` plan.

- 2026-12-26 (R-QHC43) On 2026-12-24 the maintainer chose the rebuild in `slash-menu-keeps-the-pick` and the order
  `/model`, `/effort`, `/clear`. A bare slash used to highlight `/clear`. Keeping the rows still and preferring a
  complete name keep Enter aimed at the command the user chose.

- 2026-12-26 (R-QHC43, R-27FD6) On 2026-12-24 the maintainer chose the rebuild in `slash-menu-keeps-the-pick`. The same
  `/clear` can be Farhelm's command, the agent's command or a message. The pick stays with the draft and the strip names
  it when the menu is out of sight. Enter on a fragment such as `/cl` then reopens the menu unless Escape dismissed it.
  Recalled and dictated messages stay messages. This replaces the same day's decision to accept
  `recalled-agent-clear-runs-farhelm-clear.md`. For R-QHC43 the maintainer also chose to omit agent command names with
  spaces, controls, invisible or direction-changing characters. This narrows the 2026-12-11 promise behind “rather than
  left out” to list every advertised command. A name shared with a built-in still gets its own row.

- 2026-12-26 (R-3WY57): The maintainer chose to show the latest reply's age while it can still grow. A background tool
  could otherwise leave a progress report undated for minutes. More text resets the age of that block alone.

- 2026-12-26 (R-S6JK2, R-1Q83D) The maintainer approved both changes in `container-host-and-lifecycle-follow-ups`.
  Forget points to changing a moved machine's address only when Farhelm has a machine and account to verify. The warning
  that a container image lacks recipe edits stays beside an interruption or incomplete preparation.

- 2026-12-26 (R-MVW5B, R-FMMJV, R-YNKQ8, R-4PAGG) The maintainer chose fixed warnings above bulk Delete and Stop lists
  in sidebar order. Bulk Delete starts on Cancel for any sandbox or container session, including connected ones whose
  checkout loss can be buried in a batch. A single connected session's own Delete keeps focus on the confirming button.
  Source: planning answers for `bulk-delete-fixed-warnings`.
- 2026-12-26 (R-ESR6G, R-Q6EV7, R-3XDE5, R-75ND8) On the planning page for `claude-settings-flag-clash`, the maintainer
  chose to preserve the user's visible `--settings` in commands declared as Claude and older stored Claude launches.
  Farhelm skips its hooks and warns under the usual notification rules. The maintainer approved R-ESR6G, R-Q6EV7 and
  R-3XDE5 with the resulting tracking gap, including hooks overridden by an indirect `--settings`. R-75ND8 names the
  same gap to keep the Restart guarantee consistent (R-4DGJ9).
- 2026-12-26 (R-N40W8): the maintainer chose to hide the form's key hint whenever its actions are dimmed, keeping its
  room. A waiting approval dialog gets that space, hover help and spoken names only while the form is live and isn't
  sending. Answering the approval can't help with a lost connection or an answer already sent. Source: planning
  questions of plan `dim-blocked-question-actions`.
- 2026-12-25 (R-3VV6W): The maintainer approved the context gauge beside the prompt and asked to keep the segments
  visible even below amber. A compaction threshold should appear only when known. The `direct-agent-usage` plan records
  the request and the approved mockup.
- 2026-12-24 (R-7KJS4, R-MSEN9): the maintainer accepted closing a newly opened tab before its first listing when the
  list already showed another tab. Source: triage outcome `just-opened-tab-closed-uncounted.md`, plan
  `accept-six-edge-cases`.
- 2026-12-24 (R-1K60C): the maintainer accepted that allowing an agent's Stop request also covers a run started while
  the card waited. Source: triage outcome `agent-stop-approval-ends-newer-run.md`, plan `accept-six-edge-cases`.
- 2026-12-27 (R-1K60C, R-9BG71) The maintainer kept the December 24 decision and confirmed the new wording in
  `agent-stop-card-live-tabs`. The user needs to see what Stop could interrupt. Show live status and open tab count,
  label stale or unavailable information and pause answers again when the display changes. Only a count of zero at the
  answer requires proof that no tab is open when Stop checks. See Q1 of
  `product-council/decisions/2026-12-25-accept-six-edge-cases-review.md`.
- 2026-12-24 (R-S6GA7): the maintainer accepted that a Delete already waiting on the supervisor proceeds after a host
  takeover without warning the new owner. Source: triage outcome `waiting-delete-runs-after-takeover.md`, plan
  `accept-six-edge-cases`.
- 2026-12-24 (R-1PRZX): the maintainer approved that the error beside a refused session-confirmation switch also ends
  with a configuration import that may have replaced the choice, in the rule's exact new wording. Which confirmations
  are skipped, and when they come back, did not change (R-SMCM7). Source: planning questions of plan
  `settings-pages-keep-edits`, triage outcome `trailing-config-replaced-stale-refusals.md`.
- 2026-12-24 (R-NS0X3): a close first shows a refused page Save that nobody has seen. The maintainer decided that a
  refusal does not pull the user back to its page and stays there; the plan added this step, because a refused checkout
  value leaves no unsaved edit and Settings could otherwise close with the failure unseen (R-0GZCQ). Source: triage
  outcome `refused-page-save-steals-page-and-focus.md`, plan `settings-pages-keep-edits`.
- 2026-12-24 (R-7HPJ6): the maintainer decided that Farhelm always uses what the user typed or chose last, so a draft
  discarded during a closing Save is not saved. The outcome allowed skipping a draft with nothing left to save or
  counting a discard as an edit. The plan chose to skip, which needs no new meaning for the edit counter. Until then a
  discarded checkout value or Tensorlake key stopped the closing Save with no reason shown. Source: triage outcome
  `discard-not-withdrawn-from-close-save.md`, plan `settings-pages-keep-edits`.
- 2026-12-24 (R-MMYJW, R-M5XPE, R-7RPY1, R-47Y29): the maintainer decided that stray input is ignored, so a double-click
  on a terminal link opens or saves it once, and approved the wording. The later clicks of a series also get no
  explanation where a refused click otherwise does, except on a link still held back after a refusal. Until then a
  double-click opened a page twice when the program handled the mouse. The transcript of a directly integrated agent
  keeps judging each click on its own; its double-click is a finding of its own. Source: triage outcome
  `double-click-opens-link-twice.md`, plan `terminal-links-open-whole`.
- 2026-12-24 (R-5QGED, R-35JH4): the maintainer decided that a dropped action always says so, and approved that whether
  the user has moved on is judged from the end of the drag hint's grace window, as an exception to R-8E0C9 and R-V4P1S.
  Until then the mark was taken at the release, so the copy key, which many users press right after a drag, suppressed
  the hint about that very drag. Source: triage outcome `copy-key-suppresses-drag-notice.md`, plan
  `terminal-links-open-whole`.
- 2026-12-24 (R-1TGWM): the maintainer approved the wording under which a path joined over a program's line break gives
  way to each row's own path when the host reports it missing or unreadable. Two long paths listed one per line meet
  every condition of the join, so until then neither could be clicked. The outcome also allowed refusing to join when
  the lower row is a path of its own; the plan rejected that, because it breaks real cuts in the middle of a folder
  path. The answer "can't be read" counts because the supervisor gives it for a path below a file. Source: triage
  outcome `two-long-paths-joined-as-one.md`, plan `terminal-links-open-whole`.
- 2026-12-24 (R-EYQVX): the maintainer decided that searching for "farhelm" in the launcher finds folders and recent
  setups first. Until then the agent Antigravity (Farhelm) was preselected over a folder of that name, because its name
  matched too. The rule now ranks an agent matched only by the words in parentheses after its name below both, whatever
  the agent. The outcome also allowed separate search words for each agent. The plan chose the ranking, since the
  changelog already says that "farhelm" finds this agent. Source: triage outcome
  `trailing-launcher-search-farhelm-picks-antigravity.md`, plan `launcher-finds-agents-and-models`.
- 2026-12-24 (R-P8CTX, R-Q8HQG, R-QHP63): the maintainer decided that Enter on an agent button launches also for an
  agent whose setup setting has to be read first: the press is remembered and launches once the read finds nothing to
  ask. Until then the press was dropped and nothing said so, and Launch was busy during the read. The maintainer
  approved both texts, and with them that in Replace with the remembered press goes out without another press and
  deletes the old session, with the permission shown at the press. The outcome also allowed skipping the read for an
  agent that was already chosen; the plan did not, because the first Enter would still have been lost. A later press
  that is refused drops the remembered one. The plan's executor made the same hold for a launch waiting for its checkout
  folder (R-QHP63): Enter on a recent setup that can't be used had left that launch to start later. Source: triage
  outcome `enter-on-hook-agent-chip-never-launches.md`, plan `launcher-finds-agents-and-models`.
- 2026-12-24 (R-5BEXS, R-Q8HQG): the maintainer decided that an action that is refused or dropped says so where the user
  is looking, and approved both texts. Until then "Launch without" could close the setup question and do nothing: for a
  draft that was not ready, a changed destination, a changed list of custom agents, or a YOLO setting still being saved.
  The rules now name each cause and what is said for it. The one exception was approved with them: while the line about
  a dropped template is not on screen yet, the press does nothing and the question stays, because a launch would hide
  that line. The sentence after it, about an answer pressed too early, was added later and only points to R-45WFZ. This
  extends the decision of 2026-12-13 about R-Q8HQG's alert to these answers. Source: triage outcome
  `launch-without-setup-does-nothing-silently.md`, plan `launcher-finds-agents-and-models`.
- 2026-12-24 (R-BFTM7): the maintainer decided that what the user typed or chose last wins, and that focus and typed
  text stay where they are. Until then a visit to another app, such as one to copy a model id, discarded text still
  being typed in the model field, which the rule had recorded as a known gap. The rule now says that switching to
  another app is not leaving the field. Source: triage outcome `app-switch-wipes-typed-model.md`, plan
  `launcher-finds-agents-and-models`.
- 2026-12-24 (R-BFTM7): the maintainer decided that a message is tied to what it is about and goes away with it, and
  that what the user typed or chose last wins. Until then the message about a row that had left the model list stayed
  after Enter or Tab in the emptied field and after another agent was chosen, and refused every launch. The rule now
  says what ends a message, that a click outside the field counts as leaving it with its list open or closed, and that
  an arriving model list changes only the reason while the user is in the field. Before that, the list applied the text
  there if a click elsewhere had closed the field's list. Source: triage outcomes
  `trailing-model-enter-empty-leaves-stale-row-error.md` and `model-refusal-outlives-its-fix.md`, plan
  `launcher-finds-agents-and-models`.
- 2026-12-24 (R-PZ31S): the maintainer decided that every message that says something untrue gets the smallest
  correction that makes it true. Until then a `folder:` or `recent:` search said that nothing matched while the history
  was still being read, after its read failed, and for a host that was not connected. It now says "no match" only of a
  history that was read. A `recent:` search covers two histories, the host's and the launches into new environments, so
  it waits for both. Source: triage outcome `history-search-says-no-match-while-unread.md`, plan
  `launcher-finds-agents-and-models`.
- 2026-12-24 (R-PZ31S): the maintainer decided that an effort word typed before the model list is read must not name the
  session, since what the user typed or chose last wins. Until then "high" and Enter named the session "high" and left
  the effort unchanged. The results now say that the efforts are loading. The outcome named only the loading case; the
  plan gave a failed read words of its own, because naming the session would be as wrong then and "loading" would be
  untrue. Source: triage outcome `effort-word-names-session-while-models-load.md`, plan
  `launcher-finds-agents-and-models`.
- 2026-12-24 (R-5N5HH, R-6HS4Y, R-PZ31S): the maintainer decided to fix launcher search over a chosen agent that Farhelm
  no longer offers, and over a chosen shell, and approved the wording of R-5N5HH and R-6HS4Y word for word. Until then
  either counted as a chosen agent: "grok" became a search of its models and found nothing, the results pointed to a
  Model field that the form does not have, and "yolo" over an old Grok offered to name the session. A retired agent now
  counts as none for every word, and a shell for agent and model words only, since a shell takes no permission or
  effort. The 2026-12-08 decision that a borrowed catalog does not own its families stands, and so does the one of
  2026-12-13 that a retired agent's saved Custom words stay shown until the user switches (R-P2C21), which is why
  neither Guarded nor YOLO is offered over them. The reason for a model miss follows the maintainer's answer that an
  untrue message gets the smallest correction that makes it true. Source: triage outcomes
  `trailing-retired-grok-launcher-search-hides-grok-build.md` and `shell-chosen-search-cannot-switch-to-grok.md`, plan
  `launcher-finds-agents-and-models`.
- 2026-12-24 (R-J5VZS): the maintainer decided that a remote host's old news no longer rings at startup, and allowed
  either recording each session's first live status silently or treating a last-known status as unknown. The plan chose
  the first, per host: a host's first session list belongs to the silent startup state. The other would also have
  silenced later reconnects. Until then the first snapshot alone was silent, which holds a remote host's sessions as
  they last were, so old news rang once the host had connected. The accepted gaps are not the maintainer's. The plan
  took the first: the helm reads sessions just before hosts, and the other order would make that case the common one.
  The others were added while the change was made. A supervisor that has only just started does not yet know its
  sessions' live statuses, and closing that gap would need a new mark on such rows. And because the silence covers the
  whole host, a blocked report sent before its first list is silent too. Source: triage outcome
  `startup-chime-for-old-remote-status.md`, plan `status-follows-the-agent`.
- 2026-12-24 (R-91S3P, R-S6QD9, R-G6GBH, R-KD04V): the maintainer decided that a Mark unread on the open session
  survives a reconnect and a restart of the app. Until then both opened the session again and marked it read. The app
  decides alone, from the seen record and the visit history the helm already sends, so a session that was never marked
  is left unread too when it is brought back, and output the app learns of after the first list that has the session
  counts as new. Source: triage outcome `manual-unread-erased-by-app-restart.md`, plan `status-follows-the-agent`.
- 2026-12-24 (R-ZYMSN): the maintainer approved the wider clock-skew gap: on a host whose clock runs ahead of the
  helm's, activity from shortly before the end of a timed mute can still read as unseen, since such a mute now marks
  seen only what came before its deadline. Source: triage outcome `late-mute-expiry-marks-later-output-seen.md`, plan
  `status-follows-the-agent`.
- 2026-12-24 (R-C7QWK, R-TPNTJ, R-AX2Y8): the maintainer decided that a message that says something untrue is corrected,
  the silent-hook warning among them: a command such as `/model` is an Enter too and brings no report. Until then the
  minute started at the Enter for every agent, and an agent that had exited could still get the warning. The outcome
  allowed waiting until the agent is seen working, ignoring lines that start with a slash, or softer wording. The plan
  chose to wait, at the cost that a turn too short to be sampled leaves the clock idle, and softer wording only where
  Farhelm cannot see the agent work. Source: triage outcome `slash-command-triggers-silent-hook-warning.md`, plan
  `status-follows-the-agent`.
- 2026-12-24 (R-4WQD3): the maintainer decided that work a directly integrated agent finished while its supervisor was
  away turns the session unseen, and accepted that its age then counts from when Farhelm read it, and that a question
  asked in that time keeps the older saved time. The gap for work still going on when the supervisor returns was added
  while the change was made; it follows from keeping the saved time for output read late. Source: planning question
  `finished-while-away` of `status-follows-the-agent`.
- 2026-12-24 (R-H041Z, R-T1YQK, R-2FVZK): the maintainer approved the wording under which a resize's redraw is not work
  for sessions read by counting changes, plain shells included. R-2FVZK follows from it. Source: triage outcome
  `viewer-resize-counts-as-agent-activity.md`, plan `status-follows-the-agent`.
- 2026-12-24 (R-790N1, R-C5RDQ): uninstalling a host closes its localhost tunnels, as Remove already did. R-C5RDQ had
  named neither, and an uninstall left the ports listening for sessions the app no longer listed, until Farhelm quit or
  all tunnels were closed. Source: triage outcome `uninstall-leaves-host-tunnels-listening.md`, planning of
  `host-uninstall-is-complete`.
- 2026-12-24 (R-V7BFG, R-YMYVG): the 2026-12-08 exception that keeps a custom agent's conversation reporter quiet
  through the Mac forwarder now also covers agent hooks, and R-7340V and R-N2MA1 follow. The rules for hooks already
  promised silence, but the forwarder's error reached the agent's terminal while Farhelm was being uninstalled. The
  alternative was to let the rules say that the forwarder may print then. Source: triage outcome
  `mac-hook-prints-error-during-uninstall.md`, planning of `host-uninstall-is-complete`.
- 2026-12-24 (R-S2GM6, R-D9RM5): both uninstalls name the hook files Farhelm set up for Grok and Antigravity, with how
  to delete them, and don't delete them. That is the smallest variant the triage outcome offered, and another Farhelm of
  the same user may have written the files. The maintainer accepted that a Grok hook file under a custom `GROK_HOME`
  that uninstall can't see is not mentioned. Source: triage outcome `uninstall-leaves-grok-and-antigravity-hooks.md` and
  question `custom-grok-folder`, planning of `host-uninstall-is-complete`.
- 2026-12-24 (R-D7275, R-RXATZ): the maintainer decided to give every ordinary SSH supervisor connection the heartbeat
  and the two-minute deadline that hosts with tunnels already had. An agent's request on a connection whose helm
  vanished could hang for up to about 40 minutes, and deleting its session with it. This supersedes the choice of
  2026-12-19 to leave the limit off SSH hosts without tunnels; how a host too old for the option still reaches the hello
  is in the helm client's history (R-6E396). Source: the triage outcome of `agent-command-hangs-on-dead-link.md`, plan
  `hosts-reconnect-with-reasons`.
- 2026-12-24 (R-58N4A): the maintainer decided to fix a session kept in the background waiting out its reconnect delay
  after its host returned, and the outcome asks only for a retry when the session is shown again. The rule promised a
  prompt retry for every retained terminal, so it was narrowed. Watching the hosts of hidden sessions, which would send
  a waiting message without a return, was not built. Source: the triage outcome of
  `parked-session-waits-out-reconnect.md`, plan `hosts-reconnect-with-reasons`.
- 2026-12-24 (R-ZSN74, R-SQ526, R-BPR6W, R-MB905, R-RHMWC, R-0JKHE, R-G6YCY, R-XTYXT, R-9953G): the maintainer decided
  that "not found" counts as deleted only under a key known to reach the sandbox, build or snapshot, and that the user
  can choose to forget an entry no saved key can confirm, after a warning that it may still cost money. Any "not found"
  used to count, so after a key of another project was saved, Farhelm forgot sandboxes that went on running and billing
  in the first one. The offer also comes when no key is saved or the saved one is rejected ("Offer it in both cases");
  the maintainer accepted the warning as the guard for a user who only forgot to paste a key. An unfinished build of
  another account is kept aside while the recipe goes on building ("Keep it aside and build"), although it may cost
  money beside the new one. The maintainer approved the wording of these rules (R-SMCM7). Source: triage outcome
  `replaced-tensorlake-key-forgets-live-sandboxes.md` ("Close them all, and remember which key each sandbox belongs
  to"), plan `replaced-key-keeps-sandboxes`.
- 2026-12-24 (R-QAZZH, R-QC2AG, R-4PAGG, R-YNKQ8, R-NR1D5, R-56SP9): the maintainer decided that saving a Tensorlake key
  that can't see some of what is recorded names those entries and asks first. A save used to replace the key without a
  word. The helm therefore uses a key the user is still saving for that check. The maintainer approved the wording of
  these rules (R-SMCM7). Source: triage outcome `replaced-tensorlake-key-forgets-live-sandboxes.md` ("Close them all,
  and remember which key each sandbox belongs to"), plan `replaced-key-keeps-sandboxes`.
- 2026-12-26 (R-QAZZH): the maintainer chose to ask before permanently removing the saved Tensorlake API key and to
  start on Cancel. Someone who has just pasted a replacement might expect Clear to empty only the field. Source
  `clear-deletes-tensorlake-key-unasked.md` in the triage archive.
- 2026-12-24 (R-MBG7X, R-818J3): follows from the decision that saving a Tensorlake key may have to ask first. A close
  that saves stops at that question, and a configuration import is refused while it is unanswered, because the import
  drops the page and would dismiss it. Source: triage outcome `replaced-tensorlake-key-forgets-live-sandboxes.md`, plan
  `replaced-key-keeps-sandboxes`.
- 2026-12-25 (R-NJ35R, R-42X20): follows from the decision that the user can forget a sandbox no saved key can confirm.
  Both rules named only the containers dropped by **Forget this host** as left alone on removal. The wording was not
  submitted to the maintainer, and unlike for those containers, the maintainer has not said that keeping the delivered
  credentials is accepted for a sandbox. Source: triage outcome `replaced-tensorlake-key-forgets-live-sandboxes.md`,
  plan `replaced-key-keeps-sandboxes`.
- 2026-12-24 (R-QC2AG, R-W601X, R-EGQGR, R-6J06Y): the maintainer decided that a sandbox suspended before its setup
  finished shows as Suspended and offers Resume, and that the user then runs setup again. Charges start only on Resume,
  and a launch on such a sandbox stays refused. Farhelm may use the saved Tensorlake API key to check its status while
  it is listed. The maintainer accepted that a sandbox suspended later in the same app run, after a setup that failed
  for another reason, is not noticed by itself.
- 2026-12-24 (R-G2CDR, R-QAPWR, R-Y78T9, R-2F5EB, R-NJ651, R-5Q8F9): the maintainer decided that whatever was dropped or
  refused is reported where the user acted, or in the notifications if they have moved on. So a quick launch, sequence
  prefix or Cmd+J held back by a New form waiting for the user brings that form back. Before, it did nothing, and once
  the form's notice was dismissed nothing on screen said why. This adds a case to the other R-G2CDR decision of that
  date, by which a waiting form comes back only for the same action on the same session. That Dismiss keeps the form,
  that template and Quick launch row picks in the quick switcher bring it back too, and that no template is applied were
  the plan's choices. Source: triage outcome `dismissed-launch-notice-blocks-quick-launch.md`, plan
  `launch-answers-tell-the-truth`.
- 2026-12-24 (R-QHP63, R-Q8HQG, R-EZ7S8): the maintainer decided that whatever was dropped or refused is reported where
  the user acted, or in the notifications if they have moved on. So a launch that Farhelm drops while it waits for its
  checkout folder always says why. Before, only one that had just woken its host did, and only when the lookup failed.
  For R-Q8HQG this adds a case to the wording approved on 2026-12-13. For R-EZ7S8 it narrows "could not be prepared"
  there to templates and recent setups that could not be read; that a template refused while applying keeps the plain
  line, decided the same day, stands. That an edit by the user gets a plain line and not the alert was the plan's
  choice. Source: triage outcome `dropped-checkout-launch-gives-no-reason.md`, plan `launch-answers-tell-the-truth`.
- 2026-12-24 (R-Q8HQG): the maintainer decided that every untrue message gets the smallest correction that makes it
  true, so the launcher no longer says "Not launched." when the session started or may still start. This replaces the
  part of the wording approved on 2026-12-13 that promised the prefix for every refused launch. That entry's decision on
  a quick launch refused while applying a template (R-EZ7S8) stands. The host's timeout and a new environment's unknown
  outcome already went without the prefix, which the rule had not said. Source: triage outcomes
  `replace-with-says-not-launched-after-create.md` and `launch-lost-host-answer-says-not-launched.md`, plan
  `launch-answers-tell-the-truth`.
- 2026-12-24 (R-4VP47, R-5Q8F9, R-YPHS5, R-Q6GC6, R-F8ZQN): the maintainer decided that what the user chose last always
  wins, so an edit made while a template waits for the model list drops the template, and the launcher says so. For
  R-5Q8F9 this closes the rest of the gap accepted on 2026-12-13, by which the template was applied over such an edit.
  That a press which both edits and launches then launches nothing was the plan's choice for Enter (R-YPHS5, R-Q6GC6),
  since launching would hide the message; the same was applied to the guarded answer to the YOLO question (R-F8ZQN)
  while the plan was carried out. The maintainer was not asked about either separately. Source: triage outcome
  `waiting-template-overwrites-later-choices.md`, plan `launch-answers-tell-the-truth`.
- 2026-12-24 (R-4VP47, R-5Q8F9): the maintainer decided that what the user chose last always wins, so a template picked
  before the model list is read is no longer dropped by Launch or Save as template. For R-5Q8F9 this replaces part of
  the wording approved on 2026-12-13, whose accepted gap let Launch start the plain prefill and drop the pick. Refusing
  the launch, rather than holding it and sending it later, was the plan's choice between the two the outcome allows.
  Source: triage outcome `waiting-template-dropped-by-launch.md`, plan `launch-answers-tell-the-truth`.
- 2026-12-24 (R-BFTM7, R-Y78T9, R-QR5S8, R-0S9JG): the maintainer decided that what the user typed or chose last always
  wins, so a model typed in the launcher is used when they leave the field or press Launch. Before, only Enter applied
  it, and leaving the field put the older model back without a word. Applying the text, rather than only refusing the
  launch until the user confirms it, was the plan's choice between the two the outcome allows. R-QR5S8 and R-0S9JG were
  reworded to match; the maintainer was not asked about them separately. Source: triage outcome
  `typed-model-dropped-by-launch-press.md`, plan `launch-answers-tell-the-truth`.
- 2026-12-26 (R-VB8K5): the maintainer decided that Save as template keeps Permissions checked across an agent switch
  that keeps the same safe default, including when Clone or a recent setup restored that choice. Restricting this to
  choices made by hand or through a template would lose a restored choice even though the level on screen stayed the
  same. Source: planning of `launcher-and-template-form-polish`.
- 2026-12-24 (R-VB8K5): the maintainer decided that Save as template starts with Permissions checked for the Clone of an
  agent session, because that session's level counts as the user's choice. The alternative was to check it only after a
  change in the form. A launch that recorded no level chooses none. Source: planning question `clone-permissions-ticked`
  of `folders-stay-with-their-machine`.
- 2026-12-26 (R-NNAQK, R-GAE06, R-95N90): the maintainer chose a named confirmation starting on Cancel for a template
  that Undo cannot restore. An older command can still launch even though Farhelm can no longer save it. Source:
  `unsavable-template-deleted-unasked.md` in #6855.
- 2026-12-24 (R-NNAQK): the maintainer approved the wording that only the shared save check decides between Delete and
  "Delete permanently". The template editor's own further refusals do not count, because Undo can still restore such a
  template. Source: the rule wording approved during planning of `folders-stay-with-their-machine`.
- 2026-12-26 (R-YQCPT): the maintainer approved spelling out hidden characters in New's session name and in the
  conversation ID or session file in every launcher mode that shows it. The accepted cost is that typing the literal
  text `<U+200B>` puts a zero-width space in the draft. In the conversation field the ASCII check refuses it before
  anything reaches the agent. Source: planning of `launcher-and-template-form-polish`.
- 2026-12-24 (R-YQCPT, R-3K9DF): the maintainer decided that New's folder and Replace with's session name keep showing
  hidden characters spelled out after an edit, as Clone's fields do, rather than only until the first edit. A spelling
  typed there by hand stands for that character. This extends the acceptance of 2026-11-18 to those fields. Source:
  planning question `new-folder-after-edit` of `folders-stay-with-their-machine`.
- 2026-12-24 (R-YQCPT, R-3K9DF): the maintainer decided that a code such as `<U+200B>` that stands as ordinary text in a
  first message or a template field becomes the character it names once the field is edited: "Yes, as in the launcher's
  other fields". R-YQCPT and R-3K9DF therefore name the edited message and the template editor's edited fields too.
  Source: planning question `typed-code-in-message` of `direct-composer-keys`.
- 2026-12-24 (R-EJQPF, R-N5PTQ): the maintainer decided that a folder set by a template that also names its host stays
  bound to that installation, as a folder from the host's history does, and approved the wording. Source: triage outcome
  `template-folder-follows-host-to-new-machine.md`, plan `folders-stay-with-their-machine`.
- 2026-12-24 (R-EJQPF): the maintainer decided that a folder from a host's history stays bound to its installation when
  the user switches to a managed checkout and back, and approved the wording. Until then the launcher dropped the tie
  there on purpose. Source: triage outcome `checkout-detour-drops-folder-machine-check.md`, plan
  `folders-stay-with-their-machine`.
- 2026-12-24 (R-EJQPF, R-YX48Z, R-505C2, R-8X97J): the maintainer accepted that a Clone's own folder and one picked with
  Browse or typed are not tied to the machine they came from, because accepting a new machine keeps the entry one
  logical host. Once New is open, its default host follows the entry too; source: triage outcome
  `clone-and-browse-folders-not-tied-to-machine.md`.
- 2026-12-24 (R-39HEM): the maintainer decided that automatic updates leave a host alone after a failed Uninstall until
  the user starts something there. Keeping that only in memory, so that a restart forgets it, was the plan's choice
  between the two the outcome allows. Source: triage outcome `automatic-update-reverses-failed-uninstall.md`, plan
  `host-updates-land-safely`.
- 2026-12-24 (R-V0PFN, R-QPEP8): the maintainer decided that Update works from the host's real state, so a host where
  nothing answers is asked for its installed version, and a newer one is refused. Remembering the last version seen was
  the alternative the outcome allowed; the plan chose asking, because a stored version would miss an update made from
  another computer. The outcome lets the owner check stay out for an Update of a host where nothing answers. Source:
  triage outcome `update-downgrades-stopped-host.md`, plan `host-updates-land-safely`.
- 2026-12-24 (R-5YFKT): the maintainer decided that whatever was dropped or refused is reported where the user acted, or
  in the notifications if they have moved on. A destination or file chosen after Settings has gone therefore posts a
  notice; until then the choice was dropped without a word. The maintainer allowed finishing the export in the
  background as well; the plan chose the notice, because the connection and the helm may have changed since the press.
  It covers the file window for an import too, which the finding named. The maintainer approved the rule's new wording
  the same day. Source: triage outcome `export-panel-outlives-settings-silently.md`, plan `config-transfer-is-safe`.
- 2026-12-24 (R-CC2S1, R-N5PTQ, R-818J3): an import is refused while this machine's identity is unknown or known to be
  out of date. It used to run then. An SSH host in the file that is in fact this machine went unrecognized and kept its
  permission grants, credential choices and outbound tunnels. The maintainer allowed either using the identity the
  supervisor reports or refusing until Take over is settled; the plan chose to refuse, which also covers a machine that
  has not connected yet, and the maintainer approved the new wording of R-CC2S1 and R-YQD2C the same day. The refusal
  withholds the confirming answer, since the open question leaves no way to reach Hosts. Templates are therefore no
  longer bound to a placeholder. Source: triage outcome `import-before-takeover-keeps-remote-entry-trust.md`, plan
  `config-transfer-is-safe`.
- 2026-12-24 (R-818J3): the maintainer decided that an import asks nothing when another question is open once its file
  is chosen, and that either Export & import is shown again for the import question or the visible page is remade after
  the import. Until then the question could open over any page or question, and the import then blanked the page on
  screen. The plan chose to show Export & import again, because that also puts the result in view, and to say in a
  notice that nothing was imported. Source: triage outcome `trailing-config-import-modeless-open-panel.md`, plan
  `config-transfer-is-safe`.
- 2026-12-26 (R-9XT34, R-X7G70, R-1ZM6T, R-XWERQ, R-QVCRM, R-6V6DF): the maintainer chose progress and Cancel for
  downloads, left out on 2026-12-24. Quit still ends them. The agreed mockup puts Downloads below the notices bell and
  above Metered hosts and Hosts, absent when nothing is running or waiting, with the running count. Its popover names
  the file and session, shows progress and Cancel, then "Saving…" without Cancel. The decision on stray input now covers
  a double-click on Cancel too.
- 2026-12-24 (R-9XT34, R-X7G70, R-1ZM6T): the maintainer decided that a download goes on after a session switch, and
  that the notifications say how it ended. It used to be cancelled with its terminal and nothing said so. A reset still
  ends it, under the generic notice, because the request belongs to the window's connection. Showing progress there, a
  cancel button, and downloads that survive Quit were left out. Source: triage outcome
  `session-switch-cancels-download-silently.md` ("Fix them all"), plan `files-arrive-whole`.
- 2026-12-24 (R-4NRBB): the maintainer decided that files saved on a Mac get the normal warning for downloads. This
  reverses the choice confirmed on 2026-09-07, when the app left the quarantine flag off on purpose. The maintainer also
  confirmed (R-SMCM7) that a save whose file can't be marked is refused and says why, so every save to a drive that
  can't hold the mark fails. The mark's value follows published descriptions, since Apple documents none, and neither
  the mark nor the warning had been seen on a Mac when this was written. Source: triage outcome
  `saved-files-lack-macos-quarantine.md`, plan `files-arrive-whole`.
- 2026-12-24 (R-M10FN, R-SH24Q, R-KE4A4, R-ESSR9): the maintainer decided that a save works when Downloads is on a drive
  without hard links. It takes the free name with an empty file and renames the finished file over it. An exclusive
  rename was the other way; this one works on every filesystem, while others' tests report that exFAT on macOS refuses
  an exclusive rename as it does the link. The maintainer confirmed its two accepted gaps (R-SMCM7): a file that another
  program puts at the name at that moment can be replaced or removed, and a crash or force-quit then can leave an empty
  file. Tried on exFAT and FAT volumes on Linux, a hard link was refused and the other steps worked. Such a drive also
  accepts a private file mode and ignores it, so what is staged there isn't private; none was tried on a Mac. Source:
  triage outcome `downloads-need-hard-link-support.md`, plan `files-arrive-whole`.
- 2026-12-24 (R-FSQB0, R-E2PP7, R-4MQ7F, R-76E2N): the maintainer decided that while a terminal's agent reads waiting,
  the path of a finished upload is shown and not typed, as dictation already did. Whether a supported agent takes a
  pasted path as an answer was not tested. Some questions accept free text, where the path would have been welcome, and
  that cost is accepted. Source: triage outcome `upload-path-typed-into-open-question.md` ("Ignore stray input
  everywhere"), plan `files-arrive-whole`.
- 2026-12-24 (R-FSQB0, R-PGWZB, R-ZQQ17): the maintainer decided that a terminal whose program has ended refuses files,
  images and Paste via file upload with that reason, and shows the path of an upload that was running when the program
  ended. The terminal stays connected to its last screen then, and what is typed there is discarded, so the path used to
  vanish without a word. Source: triage outcome `upload-into-ended-terminal-vanishes.md` ("Fix them all"), plan
  `files-arrive-whole`.
- 2026-12-26 (R-FSQB0): the maintainer extended the two decisions of 2026-12-24 on showing an uploaded path when the
  terminal can't take it. The path has a Copy button and stays until dismissed, even across later uploads and session
  switches. Source: plan `file-transfer-errors-and-banners`.
- 2026-12-24 (R-P2FZ3): the maintainer decided that `Turn complete` goes whenever a prompt comes right after the turn,
  even if the turn really came to nothing. An agent that takes prompts during a turn makes both look the same, and the
  stream isn't changed to tell them apart. Source: triage outcome `overtaken-prompt-shows-turn-complete.md`, plan
  `direct-transcript-reads-right`.
- 2026-12-24 (R-P2FZ3): the maintainer decided that a reattach closes a thought again when it can't tell which one the
  user had opened. Folds used to stay without exception, and since a thought is known only by its number, one the user
  never opened could be open instead. Source: triage outcome `thought-fold-moves-after-reattach.md`, plan
  `direct-transcript-reads-right`.
- 2026-12-24 (R-P2FZ3): the maintainer decided that a refusal of something the user just sent no longer ends a reply or
  thought that is still arriving. It used to, as every notice does, so the reply was split wherever the refusal happened
  to come, inside a word or a code block, until the next reattach. Source: triage outcome
  `refused-input-splits-streaming-reply.md`, plan `direct-transcript-reads-right`.
- 2026-12-24 (R-PW8TS): the maintainer decided that a reply's table indented by four or more columns, as under a list
  item, is drawn as a table at that indentation when all of its lines share it. Until then it stayed raw text, which
  Markdown calls indented code. Farhelm's reader knows no lists, so it can't tell the two apart by context. The limit of
  half the room for text came with the plan. Source: triage outcome `indented-reply-table-stays-raw.md`, plan
  `direct-transcript-reads-right`.
- 2026-12-24 (R-QTED7): the maintainer decided that Claude's `--settings` is reserved in Custom permission flags too, as
  Grok's leader flags and Codex's profile flag already were. Farhelm passes that flag itself, and a user's own beside it
  could leave one of the two unused with nothing said. Which one Claude honors was not checked; refusing is right either
  way. Source: triage outcome `claude-custom-settings-flag-overridden.md`, settled with the other gaps that leave a
  secret or permission in place or destroy files and work ("Close them all").
- 2026-12-24 (R-DMFXM): the maintainer decided that a paste into a terminal drops the ASCII control characters it hides,
  keeping tabs and line breaks. Until then only ESC was removed, and the rule promised pasted text as ordinary input
  without naming that exception. Source: triage outcome `paste-keeps-hidden-interrupt-character.md`, settled with the
  other gaps that leave a secret or permission in place or destroy files and work ("Close them all").
- 2026-12-24 (R-QHC43): the maintainer decided that Farhelm's `/clear` is refused, with nothing discarded, after each
  connect or reconnect until the conversation has been on screen. It adds one more case to the refusals that discard
  nothing. That `/clear` discards at once and without a confirmation (2026-12-11) stays. Source: triage outcome
  `trailing-enter-clear-acts-on-unseen-reconnect.md` ("Ignore stray input everywhere"), plan
  `chat-answers-match-the-screen`.
- 2026-12-24 (R-QHC43, R-ATSYP): the maintainer decided that Farhelm's `/clear` starts a new conversation or does
  nothing, and says what is in the way. It never discards a waiting message. Escape is the way to stop first. This
  replaces the choice of 2026-12-11 that `/clear` discards waiting prompts without confirmation, even if the new
  conversation is refused or fails, the sentence approved word for word on 2026-12-13 that it discards on the host
  alone, and what the entry above kept of them. The refusal until the conversation has been on screen stays, and so does
  the queue's place on the host. The reason of 2026-12-11, that a prompt for the old conversation could go to the new
  one without its context, is met by refusing while one waits. Source: `efforts/direct-agent-slash-and-clear.md`, plan
  `stop-first-then-clear`.
- 2026-12-24 (R-ZSN74, R-AGMPB, R-CGF1W, R-HE8FA): the maintainer decided that deleting a sandbox keeps a snapshot that
  a recipe uses as its base. The rules used to take every snapshot of the sandbox, and the recipe then failed at its
  next rebuild. The accepted price is that the kept snapshot still costs money. The questions state the exception
  without naming the snapshot, the recipe or that cost. Source: triage outcome
  `sandbox-delete-removes-recipe-base-snapshot.md` ("Keep snapshots a recipe uses"), plan `deletes-spare-what-you-use`.
- 2026-12-24 (R-B9MTB): the maintainer decided that Farhelm refuses a checkout folder inside its own hidden folders, the
  trash and the ready checkouts. Before, a folder in the trash was refused only while its root had an active checkout or
  that folder was already being removed, so permanently deleting an old checkout, or cleaning up a ready one, could take
  newer checkouts along. The refusal is the whole fix: checkouts that already sit in such a folder get no further
  protection. Source: triage outcomes `trash-delete-destroys-nested-archives.md` and
  `spare-cleanup-destroys-nested-checkouts.md` ("Close them all"), plan `deletes-spare-what-you-use`.
- 2026-12-24 (R-6BT3F, R-75ND8, R-3XDE5, R-Q6EV7): the maintainer decided that a supervisor start recognizes an agent
  restarted after the restored backup, and that the rule states the behavior. Such an agent used to run unseen while its
  session was judged from the backup's record, so Restart stopped it without asking (R-9BG71) and could then fail on the
  launch record it had left. On the planning page the same day the maintainer accepted that the session may show the
  backup's permission mark until its next Restart (R-B7Q33). As before, the session also keeps the backup's conversation
  until the running agent reports a newer one, so R-75ND8 and R-3XDE5 now name R-6BT3F among the accepted tracking gaps,
  and R-Q6EV7 names its OMP agents, whose reports are refused (R-4DGJ9). Source: triage outcome
  `restart-stops-hidden-working-agent-unasked.md` ("Recognize the newer running agent at startup"), plan
  `restored-backup-keeps-newer-work`.
- 2026-12-24 (R-FGZ0Q): the maintainer decided that a supervisor start keeps the attachment folder of a session its
  database does not list, and logs it. The start-up cleanup used to delete such a folder as a leftover of a deleted
  session, which cost the attachments of every newer session once an older `supervisor.db` was restored. The rule had
  named only Stop. Source: triage outcome `startup-sweep-deletes-attachments-after-db-restore.md` ("Keep unknown folders
  and log it"), plan `restored-backup-keeps-newer-work`.
- 2026-12-24 (R-N40W8, R-6V6DF): the maintainer decided that a waiting permission request takes no answer for a moment
  whenever the message box empties, by key or by click, while typing goes on. A second quick Enter after sending a
  message used to approve the request the message was about. It adds one more start to the guard the maintainer chose on
  2026-12-22 to run only from an uncovered view, and one more exception to R-6V6DF's fresh press counting as ordinary
  input. Source: triage outcome `second-enter-after-send-approves-request.md` ("Ignore stray input everywhere"), plan
  `held-keys-stay-put`.
- 2026-12-24 (R-22S0V): the maintainer decided that the key that ends a launch sequence does nothing more while it stays
  down. For a held key's automatic repeats alone it replaces the maintainer's 2026-11-18 decision, which let the Enter
  that ends an empty sequence go on to the agent. A new press still counts at once, so Escape gets no half-second guard
  here, unlike after a dialog; the council's opinion had mentioned one. Source: triage outcome
  `held-sequence-end-key-reaches-agent.md` ("Ignore stray input everywhere"), plan `held-keys-stay-put`.
- 2026-12-24 (R-S0XCJ): the maintainer decided that the accepted gap in R-S0XCJ covers new presses only: the repeats of
  a key held since before focus went home on its own reach neither a terminal nor a prompt editor. It narrows the gap
  confirmed on 2026-11-10, and for a held key's automatic repeats alone it replaces the maintainer's 2026-11-18 decision
  to leave Enter reaching the agent after an answered approval card. A new press still counts at once. Source: triage
  outcome `held-enter-on-vanishing-control-types-into-agent.md` ("Ignore stray input everywhere"), plan
  `held-keys-stay-put`.
- 2026-12-24 (R-Y35VV): the maintainer decided that a held key counts only where it was first pressed, so a focused
  terminal or prompt editor gets none of the repeats of a key that was down before focus came to it. A fresh press still
  counts at once. It adds one more exception to the keys R-Y35VV gives a focused terminal, and leaves what the earlier
  decisions say about waiting items and dictation as it was. Source: triage outcome
  `held-enter-on-session-row-types-into-agent.md` ("Ignore stray input everywhere"), plan `held-keys-stay-put`.
- 2026-12-24 (R-NXJE0): the maintainer decided that an approval card shows everything the user agrees to, or says what
  it isn't showing: "the whole point of it is to certify that what you're looking at is what you are agreeing with". A
  command longer than its box had looked complete, because the box ends between two lines and has no scrollbar. Now the
  card says how much more there is. Source: the triage outcome `approval-text-box-hides-lines-unmarked.md`, and for the
  marker's place and wording the planning page of the `approvals-show-hidden-text` plan.
- 2026-12-24 (R-2Q33Z, R-ZGZWJ): the same decision, for a card with more below its visible part: "The same marker, plus
  “sends a first message” in the heading". In a short window the message an agent wanted to send was below the fold with
  nothing to say it existed. The maintainer chose a line above the answers that every card keeps free, blank when
  nothing is hidden, over one that comes and goes and would move the answers. It counts as a pinned part (R-AVDHZ,
  R-83KZX). Source: the triage outcome `approval-card-hides-initial-prompt.md` and the planning page of the
  `approvals-show-hidden-text` plan.
- 2026-12-24 (R-ZGZWJ): the maintainer decided that "whatever was dropped or refused is reported where you acted", and
  approved this text. The reason for a refused answer stood in the card's scrolling text, before the notes, so on a long
  card the buttons went busy and came back with nothing to see. It now ends that text, and the card scrolls to it;
  pinning it beside the answers was the alternative, but a reason has no longest length, so it would need a scroll box
  of its own and would move the buttons. Source: the triage outcome `approval-refusal-reason-below-fold.md` and the
  `approval-cards-tell-everything` plan.
- 2026-12-24 (R-WEFWM): the maintainer decided that "every question and card shows the whole action and what it leads
  to, or says what it can't show", and approved this text. An agent's Delete card named the session and its saved
  history but not its managed checkout, whose folder can move to the trash; the app's own question said so. Source: the
  triage outcome `agent-delete-card-omits-checkout-trash.md` and the `approval-cards-tell-everything` plan.
- 2026-12-24 (R-HC4R4, R-6W088, R-ZZXEG): the maintainer decided that "every question and card shows the whole action
  and what it leads to, or says what it can't show", and approved these texts. A template edit that gave only a resume
  command kept the stored YOLO answer, so an old "no" covered a command nobody gave it for, and later Restarts ran that
  command without a question. Asked whether Farhelm may refuse the edit from an agent that learned from an earlier
  release that it was allowed, the maintainer answered: "Yes, refuse it from them too". Source: the triage outcome
  `template-resume-edit-keeps-yolo-answer.md` and the `approval-cards-tell-everything` plan.
- 2026-12-24 (R-C8FF5, R-SJSYW): the maintainer decided that an uninstall Farhelm continues on a host it isn't connected
  to says that sessions there couldn't be checked and any still running will end. The rules had treated a stopped
  supervisor as proof that no session runs, but sessions outlive it, and the uninstall ended them without a word. The
  plan warns rather than refuses or looks for live sessions, because the decision was to say it, what is left on the
  host can't settle whether one still runs, and a refusal could leave the host impossible to finish. The decision was
  one rule for eleven findings, "Always show it or say so": approvals mark hidden text, and warnings name the full
  consequence. Source: the triage outcome of `offline-uninstall-ends-surviving-sessions.md` and the
  `warnings-name-the-loss` plan.
- 2026-12-24 (R-D49ES): the maintainer decided that the question before a configuration import says in one fixed
  sentence that it also replaces folder trust, what agents on imported SSH hosts may do without asking, and the commands
  run in new checkouts. It had named only "checkout settings", which doesn't tell someone importing a file from somebody
  else that commands and permissions come with it. Listing which of these a file turns on was the alternative; the
  sentence is true of every file. This adds to the 2026-12-13 and 2026-12-20 decisions about the question below. The
  decision was one rule for eleven findings, "Always show it or say so": approvals mark hidden text, and warnings name
  the full consequence. Source: the triage outcome of `import-question-omits-trust-and-commands.md`.
- 2026-12-24 (R-CGF1W, R-3GKXF, R-FMMJV): the maintainer decided that the question before deleting a session in a
  sandbox or container says that its checkout is deleted permanently, not to Trash. It said only that the checkout goes,
  while an ordinary Delete moves the checkout to the trash. That the checkout skips the trash is unchanged. The decision
  was one rule for eleven findings, "Always show it or say so": approvals mark hidden text, and warnings name the full
  consequence. R-3GKXF had also called a trash delete the one path that permanently removes checkout content, which a
  Delete in a sandbox or container never fit. Source: the triage outcome of `environment-delete-discards-checkout.md`.
- 2026-12-24 (R-2DMB9): the maintainer decided that a GitHub token's delivery state is unknown from before every send,
  so that a token whose gh setup failed is still removed when None is chosen. In consequence gh's Git setup is no longer
  tied to the first token delivery: it runs whenever Farhelm has no record of a delivered token on the host, and can run
  again there. Source: triage outcome `withdrawn-github-token-stays-after-failed-gh-setup.md`.
- 2026-12-24 (R-42X20, R-GNY02): the maintainer decided that removing a credential also removes the temporary copies an
  interrupted delivery left ("Clean up copies on removal"). Source: triage outcome
  `interrupted-delivery-leaves-token-copy.md`. On the planning page of `removed-credentials-stay-removed` the maintainer
  also adopted "Check once for leftover credentials": after the update each sandbox and container is checked once
  (R-42X20, R-2DMB9), because the fix alone would only help from then on.
- 2026-12-26 (R-42X20, R-E9X79, R-GS2BM): a problem with either file could leave a withdrawn credential in the other.
  The maintainer authorized independent delivery and reporting and retry of temporary-copy cleanup on replacement in
  `credential-delivery-follow-ups`. On a sandbox or container, a warning can mean the new file is in place but an older
  copy remains. The save says so. Ordinary SSH supervisors give the same failure for both cases.
- 2026-12-26 (R-42X20): the maintainer approved extending the one-time check to ordinary SSH hosts. An interrupted
  delivery could leave copies there too, even on a host with no credentials selected. The check uses the supervisor
  connection and leaves the user's Git and agent settings alone. Source is the `credential-delivery-follow-ups` plan.
- 2026-12-24 (R-QXX9C): the maintainer decided that the cleanup a take-over calls for is recorded before taking over
  ("Record that cleanup is due before taking over"), so that taking over the local host removes the other Farhelm's
  files even when this one restarts in between. This replaces retrying only while the helm keeps running. Source: triage
  outcome `take-over-credential-cleanup-lost-on-restart.md`.
- 2026-12-24 (R-P2FZ3, R-0STE1, R-QHC43, R-X7A0R, R-Q52B9): the maintainer decided that the prompt of a directly
  integrated agent is one compact control: the reported settings on the editor's top edge, a green elbow from them to
  the draft, and the green block of Farhelm's wordmark as its caret. It replaces the rule above the editor, the `›` in
  its gutter and the line of settings under it. An idle agent's `● Ready` line goes too, since the lit elbow says it.
  That reverses the earlier choice to keep the activity line between turns, which was made so that the prompt would not
  move. The prompt still doesn't, because the transcript now takes and gives the room. The settings keep their labels,
  since "Default" alone doesn't tell which one is at its default. The strip also carries `· exp`. Its values keep the
  old line's smaller size, while its labels, and its end markers where a narrow pane needs the room, take the size of
  the app's controls. A thin green caret was not to be accepted in place of the block. That holds where a long line
  wraps exactly at the caret too, although only a function hidden from the toolkit's documentation can tell which of the
  two rows the caret is on. Source: `efforts/direct-agent-experience.md` ("Bottom-aligned conversation and compact
  prompt"), plan `direct-agent-compact-prompt`; for the wrap, the landing monitor's answer on the maintainer's behalf
  2026-12-24 (a decision to revisit), to that plan's block.
- 2026-12-24 (R-P2FZ3): the maintainer decided that a conversation shorter than the pane stands right above the prompt.
  It used to start at the top, which in a tall window put the first answer and the draft at opposite ends. Of the four
  arrangements compared this one keeps the answer, the current work and the draft together, and output never moves the
  insertion point down the screen. The accepted price is that earlier text moves up from the first wrapped line on.
  Source: `efforts/direct-agent-experience.md` ("Bottom-aligned conversation and compact prompt"), plan
  `direct-agent-compact-prompt`.
- 2026-12-24 (R-SA17S): the maintainer decided that everything works with only the keyboard, so the text that Rename and
  New group show below the name is a tab stop between the title and Cancel, and the arrow and page keys scroll it.
  Source: triage outcome `trailing-rename-body-no-scroll-stop.md`, plan `session-pane-cards-offer-help`.
- 2026-12-24 (R-7PYY6): following the maintainer's decision on "Ignore stray input everywhere", the repeats of an Escape
  still held after it cancelled a drag no longer clear the marked sessions. Source: triage outcome
  `held-escape-after-drag-clears-marks.md`, plan `session-pane-cards-offer-help`.
- 2026-12-24 (R-CCZG5): the maintainer decided to fix this among the separate, ordinary bugs, so the card of an
  interrupted session, or of one without a terminal, offers Suspend beside a message that Stop and suspend suspended
  nothing, as the row and the banner do. Source: triage outcome `trailing-recovery-card-omits-suspend-button.md`, plan
  `session-pane-cards-offer-help`.
- 2026-12-24 (R-1QBY8, R-E517W): the maintainer decided that whatever is dropped or refused is reported where the user
  is looking, so the YOLO question of a Replace asked on a session's row shows at the open session while the sidebar
  does not draw that row. Source: triage outcome `hidden-row-yolo-question-disables-header.md`, plan
  `session-pane-cards-offer-help`.
- 2026-12-23 (R-VZRF9): the maintainer chose to keep refusing `farhelm agent create --recipe` when the recipe runs only
  in a container and no container host is named, and to have the refusal say how to fix it. Starting it on the host New
  container would pick was the alternative; that host can be the user's own machine, though the agent never named it.
  Source: the planning questions page of the `sandbox-template-places` plan.
- 2026-12-23 (R-N40W8): the maintainer asked that a permission request say why it can't be answered while an approval
  card waits, with keys going on to type, and that it look unanswerable until its 400 ms guard is over. Nothing had said
  why the request was dead, and a new one looked ready while it ignored every answer. The maintainer chose to keep it
  dimmed in an inactive window and behind a menu or dialog too, until 400 ms after the user is back, over an ordinary
  look while they are away. What the guard accepts did not change. Source: the TODO entry "Explain why a permission
  request can't be answered yet" and the planning questions page of the `permission-request-blocked-reason` plan.
- 2026-12-23 (R-AJ5AV, R-865TB, R-2DMB9, R-3241S, R-JEW0T, R-TJCEE): the maintainer decided that choosing a GitHub token
  for a host is enough for Git there to use it for github.com, with no separate switch, and that the chosen token wins
  over the user's own credential helpers for that one host. If those helpers stayed in the list, Git would hand them the
  token after a successful use, and `store` or the macOS keychain helper would save it. This supersedes the half of the
  2026-12-08 decision that an ordinary SSH host gets `GH_TOKEN` alone, and the 2026-12-10 wording of R-TJCEE, R-865TB
  and R-2DMB9. R-3241S loses its missing-gh warning and retry, because private clones no longer need gh. R-JEW0T accepts
  that until Update an older supervisor adds only `GH_TOKEN`, so a recipe host without gh fails private clones without a
  warning. The settings go in the environment because `gh auth setup-git --force` edits `~/.gitconfig` and replaces the
  user's github.com helper there. They go in `GIT_CONFIG_PARAMETERS`, which Git's own `git -c` uses but its manual does
  not describe, rather than the documented `GIT_CONFIG_COUNT`: with the count, an agent that filters variables named
  like keys leaves every Git command failing, a startup file's own count drops Farhelm's settings, and Git before 2.31
  ignores it (compared offline with Git 2.43.0 and Codex 0.180.0; Git 2.17.1 ignores the count and accepts the settings
  Farhelm sends). Source: the planning questions page of the `git-credentials-ssh-hosts` plan.
- 2026-12-23 (R-DHHS2): the maintainer chose to have the launcher remind the user to register Farhelm's SSH key only
  until the first snapshot is built, and approved the rule's wording. Building a snapshot uses the key. After that, a
  key created again or an API key from another Tensorlake account brings no reminder, and the refused launch names the
  remedy. Keeping the Settings button after that, or the reminder as well, were the alternatives. Source: the planning
  questions page of the `sandbox-launcher-polish` plan.
- 2026-12-23 (R-KCWCF, R-MRGZF, R-VB8K5, R-0ZDVS): Save as template is offered for a new sandbox or container and stores
  its recipe and place, never a host. R-KCWCF had deferred it, and the 2026-12-20 confirmation cited that rule for
  grouped environment actions. The maintainer's TODO entry "Wave 3: session launcher polish" asked for it for sandboxes.
  Planning extended it to containers, which follow the sandbox contract (R-ADKGZ). Source: planning of
  `sandbox-launcher-polish`.

retired: R-KCWCF

- 2026-12-23 (R-YC4WY, R-N40W8, R-K1HWE, R-WSGMQ): the maintainer confirmed the contract for a form a directly
  integrated agent asks the user to fill in: it stands in the prompt editor's place, never in a dialog, gives way to
  permission requests, and shares their 400 ms guard for Submit, Decline and Cancel question, which an open agent
  approval card holds back too. The three presentation choices come from the approved mockup linked in
  `efforts/direct-agent-experience.md`: open if idle, one question at a time, and show the answers in the row it leaves.
  None of them is a setting. A chat question in a reply stays chat, since a guess from its wording would sooner or later
  answer something nobody asked. Source: the planning questions page of the `direct-agent-antigravity-questions` plan.
- 2026-12-23 (R-1AA63, R-GF2M4): the maintainer confirmed one narrow exception for that form. It may open by itself
  where the prompt editor is, the first time it is in view, when focus is already there and the editor is empty and has
  been left alone for 400 ms, or at once when the user switches to a session whose form already waits and whose editor
  is empty. Someone who isn't typing is most likely waiting for the agent. If typing races the opening, the text wins
  and the form is put away. Source: the same page.
- 2026-12-23 (R-ATSYP, R-Y35VV, R-27FD6): the maintainer confirmed that while such a form waits, open or put away, Enter
  doesn't send a draft, and Escape and Ctrl+C don't stop the turn. A prompt sent then would only wait behind the
  question, and the user may think it is the answer. Stopping the turn withdraws the question, which nobody means by a
  reflex. A dictated prompt isn't sent by itself either. A permission request alone keeps the older behavior. Source:
  the same page.
- 2026-12-24 (R-ATSYP, R-YC4WY, R-N40W8, R-0STE1, R-P2FZ3, R-6V6DF): the maintainer decided that Escape, pressed again
  and again, gets a directly integrated agent idle from any state, whatever the editor holds, so that a user always has
  one way to stop first and clear afterwards. This replaces three confirmations. The 2026-12-12 and 2026-12-13 ones
  (R-ATSYP), approved word for word, let Escape take back a queued prompt only with the editor empty, and the second
  gave up on a press while the newest prompt was on its way to the queue. The one of 2026-12-23 kept Escape from
  stopping a turn that waits on a form. Its other half stays: Ctrl+C still doesn't, because that key also clears a
  draft. Escape shows each step, so nobody withdraws a question by one reflex. Its stop may refuse a permission request
  without the 400 ms pause, since refusing is the safe answer. A stop that doesn't work now says so and names Restart,
  where before the turn just ran on. Source: `efforts/direct-agent-slash-and-clear.md`, plan `stop-first-then-clear`.
- 2026-12-24 (R-ATSYP, R-QHC43, R-P2FZ3): The maintainer chose to hold messages in the app while `/clear` opens a
  conversation. This replaces the 2026-12-13 decision to send them to the host at once for that interval only. If
  opening fails, they come back. Sending them to the old conversation would give the agent a message in the wrong
  context. Closing the app or resetting its window's connection to the helm loses messages the host hasn't saved. The
  maintainer accepted that limit. A gap in agent output says nothing about a send. When the host can't settle it after a
  reconnect, the app keeps the text under Up and says it may have arrived. See plan `keep-typed-messages` and triage
  outcomes `trailing-multiple-before-clear-in-flight-dropped.md` and
  `trailing-cutoff-prompt-note-claims-not-received.md`.
- 2026-12-24 (R-ATSYP, R-QHC43): On 2026-12-23 the maintainer chose to keep the full text of messages the agent never
  got, even across app restarts. On 2026-12-24 the maintainer included messages that might have arrived, chose 128
  messages and 1 MiB per session with a warning when the oldest go, and chose to remove them when `/clear` opens a new
  conversation. This replaces the 2026-12-13 provision for only a warning on Restart. The new run still starts with an
  empty queue. See plan `keep-typed-messages` and triage outcomes
  `trailing-closed-run-discards-later-in-flight-prompts.md` and `echoed-prompt-lost-at-supervisor-stop.md`.
- 2026-12-24 (R-ATSYP): One press of Escape takes back a message even if the app hasn't heard that it is waiting yet.
  This supersedes the `stop-first-then-clear` choice to require a second press in that case. The supervisor knows
  whether the message is waiting or running when it gets the stop, so the user needn't wait for a round trip to find out
  which. Source: plan `keep-typed-messages`.
- 2026-12-23 (R-N40W8, R-WSGMQ, R-Y35VV): the maintainer chose to treat any waiting agent approval card as covering a
  direct agent's ask bar, and approved the wording of all three rules. A card is drawn over the session without taking
  focus, so it could hide the bar while the 400 ms guard ran out underneath, and a key then approved a request the user
  could not see. Following whether the card really overlaps the bar was rejected, since a key can arrive between the
  card and the first frame that lays it out. So the bar also waits in a tall window where the two don't touch. A "too
  late" notice left with no card waiting doesn't count. In R-Y35VV this narrows approval 18 of 2026-12-08, which gave
  the surface its own ask bar's keys while an item waits. Source: the planning questions page of the
  `approval-cards-cover-ask-bar` plan.
- 2026-12-22 (R-GHTWC, R-YKJJ5): the maintainer chose to show the sandbox size and the possible billed snapshot
  preparation on an agent's new-environment approval card, beside the billing, Suspend and Delete text it already had.
  Allow is the only confirmation for such a launch, and the card used to name neither. The pricing link and the idle
  timeouts stay off the card. One new card kind covers sandboxes and containers, so a window that can't show the new
  facts can't approve either; source: triage outcome `trailing-agent-launch-env-card-omits-size-and-prepare.md` and the
  planning questions of the `agent-launch-env-card-size-prepare` plan
- 2026-12-22 (R-GTD84, R-2EJVX): the maintainer chose to cap what a configuration can push to the app at 32 MiB, and to
  limit an SSH host's address and remote paths to 4 KiB each and a wrapper to 16 KiB and 256 words. An imported file
  could otherwise hold more than the app's 64 MiB connection limit, and the app could then never connect again until
  someone edited the database by hand. The per-value limits apply to ordinary saves as well, so a helm never saves what
  it refuses to export. In the same answers the maintainer chose to hold imported templates to every rule that all
  releases enforced, and to keep loading the older shapes that later rules only refuse on save; source: triage outcome
  `trailing-config-bundle-unbounded-snapshot-brick.md` and the maintainer's answers while planning
  `config-bundle-snapshot-cap-invariants`
- 2026-12-22 (R-N40W8, R-K1HWE): the maintainer chose to start the permission guard, and the check that each option was
  shown in full, only from an uncovered view in an active window. Both used to run underneath a reconnect card, a dialog
  or a dimmed view, in an inactive window and behind another tab or session. A key pressed just as the request came into
  view could then approve it unread. The highlighted option stays, since the request is the same; source: triage outcome
  `trailing-ask-bar-guard-arms-while-covered.md`
- 2026-12-22 (R-D49ES, R-CC2S1): the maintainer chose to clear the permission grants, saved credential choices and
  outbound tunnels of an imported SSH host whose identity matches the importing machine's. Import already dropped that
  identity, so they would have gone to whichever machine answered at that destination first. The import question counts
  only the tunnels that get installed; source: triage outcome
  `trailing-import-colliding-ssh-host-keeps-grants-and-creds.md`
- 2026-12-22 (R-H5QV0): the maintainer chose that "Create Tensorlake sandboxes without asking" authorizes launching the
  chosen recipe at its current saved size, even when that size changed after the launcher last showed it. The trailing
  review had proposed refusing or asking again in that case. In the same answer the maintainer chose to show the size on
  agents' approval cards, where the Allow is the only confirmation; source: triage outcome
  `trailing-launcher-creation-question-reads-live-state.md` (Q10)
- 2026-12-22 (R-2BNDN): the maintainer chose that "Create Tensorlake sandboxes without asking" authorizes Add host to
  create from the chosen recipe at the saved size its probe finds, even when that size changed after the form showed it.
  The trailing review had proposed asking after all in that case; source: triage outcome
  `trailing-add-host-skip-ignores-displayed-size.md` (Q10)
- 2026-12-22 (R-YNKQ8, R-DJG9G, R-HW2HV): the maintainer decided that host setup, uninstalling Farhelm from a host and
  creating a sandbox in Add host start on Cancel, and approved R-YNKQ8's wording. These questions open only once Farhelm
  has checked the host, so an Enter pressed just after one appeared went ahead. R-YNKQ8 listed setup and uninstall among
  the confirmations that start on the confirming button, while R-DJG9G said that questions arriving later start on their
  harmless answer; source: the maintainer's second planning page of 2026-12-22 for the `act-on-shown-frame` plan.
- 2026-12-22 (R-AM9XZ, R-655AB, R-G5W07): The maintainer asked that emptying a host's checkout Trash hold off idle
  suspend, and kept that part when narrowing the `helm-hosts-and-launch-gaps` plan. The hold ends when the host answers
  or the request fails, not when the file removal finishes. Source: the TODO entry on gaps in how the helm handles hosts
  and launches, and the plan's 2026-12-22 planning pages.
- 2026-12-22 (R-RA9ED, R-V0VJX, R-Q6EV7, R-75ND8, R-3XDE5, R-3VMY2, R-NWSAY, R-T7RS3, R-EM332, R-HDBQ0): On the planning
  page of the `helm-hosts-and-launch-gaps` plan the maintainer accepted that existing sessions whose Custom flags
  contain a bare `--` aren't repaired. Farhelm used to save its own arguments after that `--`, where the agent reads
  them as plain text. Codex sessions saved like that, and copies of their stored command, keep running without
  `--no-daemon` and without the effort, trust and API endpoint Farhelm's per-session profile carries. Claude, Codex,
  Muse and OMP sessions saved like that never report their conversation, and Restart doesn't resume one captured before
  Restart with saved such a launch, because the agent reads the selector as plain text too. For the same reason Restart
  doesn't resume Antigravity (TUI) sessions saved before #5021, although those can report their conversation. New
  launches put the arguments before the `--`.
- 2026-12-22 (R-ZASES): the maintainer chose to correct the folder-trust help in Settings and to pin what it must
  disclose. A plain-language rewrite had shortened it to say that restarting a session keeps its trust choice and that
  sandbox sessions trust their folder. Restart with and sandboxes created with Add host follow the switch, so both were
  wrong. The rewrite had also dropped the Command exclusion and the warning that an automatically approved agent can
  choose any folder; source: triage outcome `trailing-agent-trust-scope-disclosure-inaccurate.md`
- 2026-12-24 (R-MC1DX): the maintainer chose to fix the rare cases where Farhelm "would act wrongly or leave you stuck".
  Send waiting without end for macOS to close the microphone is one of them. Nobody has seen macOS hang there. The
  planner chose the ten seconds, because closing can be slow and a report that comes too early costs another Send, and
  chose to keep the recording without sending it, because its last moment may be missing. Source: triage outcome
  `voice-send-waits-forever-for-microphone.md`, plan `voice-stops-and-sends`.
- 2026-12-24 (R-27FD6): the maintainer went with the product council's opinion, which was to fix a dictated prompt that
  could send itself into the conversation a `/clear` had just opened. Such a prompt now waits in the draft. The planner
  counts the recording as under way from Send, including while the microphone delivers its last audio, and left alone
  that attaching to the new conversation ends a recording whose microphone is open. Source: triage outcome
  `trailing-direct-agent-clear-allows-voice-autosubmit.md`, plan `voice-stops-and-sends`.
- 2026-12-24 (R-D30DP, R-4MQ7F): asked whether an action that fails, is refused or is dropped should always say so where
  the user is looking, the maintainer chose "Fix them all". For a dictated prompt whose terminal agent reads ended when
  the upload finishes, that means typing nothing and keeping the recording with its uploaded copy, as for a waiting
  agent. Only delivery asks for the ended status. The planner kept it out of starting a recording and of Send, because
  the row can lag after a Restart and would refuse a running agent. Source: triage outcome
  `trailing-terminal-voice-fails-open-on-ended-status.md`, plan `voice-stops-and-sends`.
- 2026-12-24 (R-6VHWT): asked whether a group of separate, ordinary bugs should be fixed, the maintainer chose "Fix them
  all". For a lone dictation modifier used to type a character or shortcut where dictation can't start, that means the
  refusal goes as soon as the other key joins. Showing it only once the modifier is released alone was the other shape
  the outcome allowed. The planner rejected it, because someone who presses the key and starts talking has to see at
  once that nothing is recording. Source: triage outcome `trailing-lone-modifier-chord-leaves-voice-error-pill.md`, plan
  `voice-stops-and-sends`.
- 2026-12-24 (R-PPJJJ, R-2P4J5, R-3J7J9, R-6VHWT, R-EF4P7, R-E29QB, R-YC4WY, R-D30DP, R-TQH4R, R-AM9XZ, R-Y35VV,
  R-X7RG1, R-B6QNX, R-DBDAA, R-R3P45): asked what should happen to dictated speech when something interrupts it, the
  maintainer chose "Keep it, even if you switch away or quit". Only Escape, Cancel or Discard throws speech away. The
  recording is saved privately on the user's computer until it's delivered. This replaces their choice of 2026-12-21
  that a ten-minute timeout discards the recording. The limit on opening a microphone remains, and with it the limit on
  how long that keeps a sandbox awake. A failed microphone no longer leaves an open recording that waits for a
  replacement, so that wait, its own ten minutes and its Escape are gone. Switching away, a lost connection, a suspended
  host and losing the window during a hold used to discard the recording too. On the planning page the maintainer also
  confirmed the kept recording's bar and the window notice as sketched there, including the offer to send a recording to
  the open session when its own is gone. That notice has no Dismiss, because nothing else reaches the recording. They
  kept one exception to "only Escape, Cancel or Discard": pressing another key while holding to talk still discards the
  recording. Source: triage outcomes `lost-microphone-discards-dictation.md` and `dictation-lost-when-agent-exits.md`,
  and the planning page of the `keep-dictated-speech` plan, which executed them.
- 2026-12-24 (R-2P4J5, R-D30DP, R-27FD6, R-DYVZK): the same decision covers leaving right after Send. What was heard
  uploads without another Send, and nothing is typed for a user who isn't looking. It used to be thrown away if the
  recorder hadn't finished. A chat that is no longer shown keeps the recording instead of adding the prompt to its draft
  unseen. Source: triage outcome `sent-dictation-lost-on-quick-switch.md`, executed by the `keep-dictated-speech` plan.
- 2026-12-24 (R-MC1DX, R-D30DP, R-27FD6, R-3J7J9, R-DYVZK, R-EYM56, R-2N7QS): the same decision covers a failed upload.
  Its completion criterion is to keep the recording until the host has it, with Retry and Discard. A failure, or leaving
  during the upload, used to cost the only copy of the speech. This overrides the maintainer's choice of 2026-11-12 that
  nothing tracks its fate across a reset, for dictated recordings only. That the copy goes once the prompt is in, that a
  finished upload is reused, and that a recording sent to another session belongs to that one are the planner's or the
  executor's design. Source: triage outcome `failed-voice-upload-loses-recording.md`, executed by the
  `keep-dictated-speech` plan.
- 2026-12-24 (R-D30DP): the maintainer decided that moving the mouse over a terminal no longer counts as typing. Over an
  agent that tracks all motion it used to stop the automatic Enter after dictation, though the pointer can cross a
  terminal nobody is using. Farhelm therefore presses Enter in one case where it used to hold back. The maintainer
  approved the wording of that exception the same day. That presses, drags and wheel turns still count is the planner's
  reading of the outcome, which names only motion with no button held. Source: triage outcome
  `pointer-motion-counts-as-typing.md`, executed by the `terminal-scrolls-and-draws` plan.
- 2026-12-22 (R-D30DP): on the second planning page of the `terminal-dictation-and-links` plan the maintainer chose that
  composed text at the handover also leaves Enter to the user, since abandoning it sends no input that a later check
  could see.
- 2026-12-22 (R-D30DP): Triaging the trailing review, the maintainer chose to start the terminal voice prompt's Enter
  checks when Send stops the recording. They used to start with the upload, after the recorder delivered its last
  buffer. By then the recording pill was already gone, and Enter could submit whatever the user had typed in between.
  The ten-minute automatic send has no Send to start from, so its checks still start at the handoff to the upload.
- 2026-12-21 (R-AM9XZ, R-0AT2H, R-655AB, R-QC2AG): In the `sandbox-idle-shells` plan the maintainer superseded only the
  extra shell tab check from December 20. While connected, the helm may use the saved Tensorlake API key to auto-suspend
  either kind of billed sandbox after the configured idle interval even when a command is running in an extra shell tab
  or its activity is unknown. The command freezes until Resume. Settings → Hosts warns beside the idle timeout that even
  a quiet foreground command in an extra shell tab can pause until Resume. Input in that tab still resets the timer. The
  fresh complete listing, session status, recording, approval and operation checks, manual consent and disconnected
  timeouts remain unchanged.
- 2026-12-21 (R-6VHWT, R-EF4P7, R-Y35VV, R-N40W8, R-ATSYP, R-869QJ, R-174A5, R-W8J6F, R-VM3S6, R-X3S14, R-JV4T2,
  R-SSWX3, R-RSZ8T, R-WTM2M, R-NV6YA): In `voice-cancel-hint` the maintainer confirmed that a user holding a lone
  modifier to dictate can cancel one-handed with any nearby key. Show how during the hold. Farhelm consumes the
  cancelling press and its repeats even after the modifier comes up. The maintainer accepted losing ordinary shortcuts,
  editing and terminal input on the chosen side for that press, including with Command, Control or Shift configured.
  With the default Right Option, pressing 1 to cancel can neither select nor answer a permission request. Left Option+1
  still answers under the usual guards. Mouse gestures and hands-free typing keep their ordinary behavior. This decision
  covers keys Farhelm handles. macOS or an input method may already have acted.
- 2026-12-21 (R-AM9XZ, R-2P4J5, R-PPJJJ): In `voice-recording-suspend-cap` the maintainer chose to keep the sandbox
  awake during dictation and put a fixed ten-minute limit on each microphone opening and each pause for a replacement
  input. A timeout discards the whole recording with an error, even mid-switch, so an unanswered permission prompt or
  forgotten retry cannot keep a sandbox billing indefinitely. The maintainer accepted that a stream that delivers its
  first buffer and then stalls without reporting an error can still keep the sandbox awake indefinitely.
- 2026-12-26 (R-AM9XZ) The Mac recorder already checks for progress after the first buffer too. Five seconds without new
  samples ends recording and releases the hold. The indefinite stall accepted on December 21 overlooked that check. The
  correction describes `crates/farhelm-desktop/src/voice.rs` and `crates/gui/farhelm-gui/src/voice/controller.rs`.
- 2026-12-24 (R-2P4J5, R-22S1P): the maintainer accepted a shorter limit inside the ten minutes decided on 2026-12-21
  for opening a microphone: one that delivers no first audio within five seconds after macOS starts the recording has
  failed; source: triage outcome `slow-microphone-refused-after-five-seconds.md`, plan `rules-hosts-and-app`.
- 2026-12-20 (R-3WY57): In the `antigravity-acp-turn-timing` plan the maintainer chose to age each completed visible
  reply block from its last observed text, with that instant in the viewer's local time on hover. Work that keeps the
  turn open must never make an earlier reply younger. The maintainer chose `m:ss` or `h:mm:ss` for running and frozen
  spans alike and limited tool timing to the bounded transcript. A tool whose start is gone on reattach has no duration.
- 2026-12-20 (R-Y8JWQ): The maintainer confirmed that needing a helm–supervisor protocol bump is never a downside of a
  design choice: make the right decision first, then bump `PROTOCOL_VERSION` if needed.
- 2026-12-20 (R-K9N6P): The maintainer requires documented interfaces intended for the integration across all direct
  harnesses, even when that leaves a feature unavailable. Audit existing Antigravity assumptions in the first planning
  round and bring unsupported behavior back to the maintainer before changing it.
- 2026-12-20 (R-QC2AG, R-4MQ7F, R-0AT2H, R-AM9XZ, R-655AB): The maintainer approved connected idle auto-suspend for both
  standalone and session-owned billed sandboxes, including the background Tensorlake API call with the saved key. The
  timeout defaults to 30 minutes and can be changed or disabled. A fresh host-wide read checks raw status and shell
  children. Waiting, idle tabs and zero sessions permit suspension. Pending approvals inhibit the asking host. Active
  input resets the timer, but a wrong status can still freeze a working agent until Resume. Source:
  `disposable-auto-suspend` planning decisions.
- 2026-12-20 (R-PKRT6, R-K8ZS0): The maintainer chose a count below the notices bell and above Hosts for all registered
  billed environments running or possibly billing, including standalone hosts. A press goes to Hosts. There is no
  separate popover or second set of controls. Source: `disposable-visibility-and-vocab`.
- 2026-12-20 (R-3YMM2): confirmed with the maintainer that Hosts and attention show an unaliased session-owned
  environment by recipe, provider and short resource suffix. A session rename leaves this label alone.
- 2026-09-07 (R-4DGJ9, R-F64VS, R-SMCM7, R-Y07XH): the old product spec's maintainer-confirmed decisions section, its
  introduction included, was confirmed with the maintainer as a whole. Many decisions in it carry later dates of their
  own; the entries below date each subsection's decisions by the date the text gives them and keep 2026-09-07 only for
  those it does not date; source: P0586-P0588
- 2026-09-07 (R-DCCV6): the host-isolation boundary under "Healthy local filesystems", which the text does not date, was
  part of the section confirmed as a whole; the subsection's other decisions are dated later, so this paragraph may be
  later too; source: P0591
- 2026-09-19 (R-DCCV6): the text records the healthy-filesystem assumption under "Healthy local filesystems" (each
  host's local filesystem is assumed healthy, with host isolation as the boundary) as confirmed with the maintainer on
  this date (the section was confirmed as a whole on 2026-09-07); source: P0589
- 2026-10-11 (R-DCCV6): the text records the denial-of-service override of the host-isolation boundary under "Healthy
  local filesystems" as confirmed with the maintainer on this date (the section was confirmed as a whole on 2026-09-07);
  source: P0592
- 2026-11-04 (R-DCCV6): the text records the full-disk extension under "Healthy local filesystems" (the
  healthy-filesystem allowance extended to a full disk, including the loss of durable state such as a Resume offer,
  amending the 2026-09-19 decision) as confirmed with the maintainer on this date (the section was confirmed as a whole
  on 2026-09-07); source: P0590
- 2026-12-24 (R-DCCV6): the maintainer decided on 2026-12-24 that a failed restart keeps the old conversation, and made
  that the one exception to the healthy-filesystem allowance confirmed on 2026-09-19 and 2026-11-04 (R-4DGJ9): a
  directly integrated agent's failed Restart whose undo cannot be saved leaves the session usable. The maintainer
  accepted two limits on the same date: Stop and Restart work again only once the database accepts writes, and after a
  restart of the supervisor the session cannot be opened until the user restarts it; source: triage outcome
  `refused-restart-undo-wedges-session.md`, plan failed-restart-keeps-conversation, PR 02.
- 2026-12-24 (R-DCCV6): the maintainer accepted that a network drive used for checkouts that stops responding is treated
  like a local filesystem that hangs, so a supervisor that starts then may keep its whole host unreachable until the
  drive responds. Asked whether Farhelm itself may refuse to open when such a drive holds checkouts on the machine the
  app runs on, the maintainer accepted that too: Farhelm adds no complexity for slow or failing filesystems and gives
  network drives no special support. This extends the entries of 2026-09-19 and 2026-11-04; source: triage outcome
  `hung-checkout-mount-blocks-host-startup.md`, plan `rules-hosts-and-app` and its planning question.
- 2026-10-14 (R-45469, R-4884P, R-5BT61, R-5Z6TC): the text records the decisions under "Power-loss durability of
  terminal file downloads and checkouts" as confirmed with the maintainer on this date (the section was confirmed as a
  whole on 2026-09-07); source: P0593
- 2026-09-07 (R-09A25, R-1QVQG, R-790N1, R-AHFM9, R-AJH9F, R-C77XD, R-N7GHQ, R-NX4XQ, R-R1GH5, R-R4XDT, R-R9RPJ,
  R-RKE1Q, R-T7TZV, R-V1P6N): the decisions under "Waiting between operations on one host" that the text does not date
  were part of the section confirmed as a whole; the subsection opens with a decision dated 2026-09-28, so these may be
  later too; source: P0595-P0604
- 2026-09-28 (R-EMX7P, R-F39XV): the text records the queueing of management operations and registration edits under
  "Waiting between operations on one host" as confirmed with the maintainer on this date (the section was confirmed as a
  whole on 2026-09-07); source: P0594
- 2026-09-07 (R-F7JYD): the boundary under "Slow hosts" (work that is long even on a healthy host), which the text does
  not date, was part of the section confirmed as a whole; the subsection opens with a decision dated 2026-10-01, so it
  may be later too; source: P0606
- 2026-10-01 (R-2N1JJ): the text records the slow-host decision under "Slow hosts" (a slow host is slow) as confirmed
  with the maintainer on this date (the section was confirmed as a whole on 2026-09-07); source: P0605
- 2026-10-01 (R-039HR): the text records the decisions under "Paths that are not valid UTF-8" (such paths are
  unsupported and refused) as confirmed with the maintainer on this date (the section was confirmed as a whole on
  2026-09-07); source: P0607
- 2026-09-07 (R-0ASFV, R-XH7Z4): the decisions under "Evidence after resumability is withdrawn" were part of the section
  confirmed as a whole; source: P0608
- 2026-09-07 (R-254X4, R-EMQZT, R-KJ9BA, R-WP6AH, R-ZBSXP): the decisions under "Desktop Quit" were part of the section
  confirmed as a whole; source: P0609
- 2026-09-07 (R-Q86B5): the decisions under "Provisioning download sanity limit" were part of the section confirmed as a
  whole; source: P0610
- 2026-10-01 (R-77V0C, R-AZHTV): the text records the decisions under "Provisioning transfers time out only on stalls"
  as confirmed with the maintainer on this date (the section was confirmed as a whole on 2026-09-07); source: P0611
- 2026-09-07 (R-QV14R): the decisions under "Partial deletion" were part of the section confirmed as a whole; source:
  P0612
- 2026-09-07 (R-J2AWW): the decisions under "Terminal-tab working directory" were part of the section confirmed as a
  whole; source: P0613
- 2026-09-07 (R-TD0NZ, R-FP4NW): the decisions under "Optional parent metadata" were part of the section confirmed as a
  whole; source: P0614
- 2026-09-07 (R-0H0EZ, R-0H1RR, R-0QNVS, R-0RC7R, R-0YRVA, R-0Z07M, R-19PR4, R-27AG8, R-2XF7D, R-313KE, R-3B3G0,
  R-45WQF, R-6ECXQ, R-778KG, R-7SH56, R-8A4M7, R-8HYVR, R-9E7MH, R-A0W0N, R-A4AXM, R-ADKGZ, R-APDPJ, R-ARS4Z, R-AZ03K,
  R-BNK7N, R-CEJ97, R-CFVNN, R-CNTV1, R-CNX5B, R-CWJ7Q, R-D683N, R-DJ308, R-DNXMR, R-EAJQB, R-EC0HD, R-ESEV3, R-G5AX6,
  R-GCBXV, R-GMYWK, R-H5CYA, R-HH78C, R-HKQQ0, R-JB4S7, R-KKFCJ, R-KWVGX, R-MJRF6, R-R6CE3, R-RQ73C, R-S1AE1, R-S51VJ,
  R-S6JK2, R-TCVAF, R-TV9YX, R-VJVZW, R-W0PQ8, R-XJNJ2, R-XNR62, R-Y88XN, R-YKTFS, R-YQE0R, R-ZKWC6): the decisions
  under "Container sessions" were part of the section confirmed as a whole; source: P0615-P0626
- 2026-09-07 (R-1ZSRD, R-217GB, R-6BR2C, R-TS670, R-YMZW6): the decisions under "Retired containerized sessions" were
  part of the section confirmed as a whole; source: P0627-P0628
- 2026-09-07 (R-0FQEB, R-0T985, R-18NTD, R-19TKQ, R-2AJ7R, R-2GEDF, R-2YMN1, R-3C1FE, R-4BWD2, R-4DZPF, R-4NRBB,
  R-51PNZ, R-53E06, R-569FE, R-6QGPK, R-6WGM2, R-70868, R-8HR8Y, R-A0TVB, R-B9R0S, R-BBQHE, R-BDRZG, R-BEJTJ, R-BN9KY,
  R-C772H, R-D3VYB, R-DBDD3, R-DBW0W, R-E5YEC, R-EQS6E, R-M5KBT, R-NM54E, R-P137J, R-R09QX, R-S1HJ8, R-SDDRG, R-V3N05,
  R-X4TWQ, R-XH6XQ, R-Z0J91): the decisions under "Local authority and trust between hosts" that the text does not date
  were part of the section confirmed as a whole; the subsection also holds decisions dated 2026-09-28 to 2026-11-12, so
  some of these may be later too; source: P0629-P0636, P0638.1, P0638.4, P0638.5, P0639-P0644, P0646
- 2026-09-28 (R-DQY5W): the text records the decision under "Local authority and trust between hosts" that command lines
  are not secret from agents as confirmed with the maintainer on this date (the section was confirmed as a whole on
  2026-09-07); source: P0645
- 2026-10-10 (R-07RYQ, R-ZTSHZ): the text records the escaping of host-supplied text under "Local authority and trust
  between hosts" as confirmed with the maintainer on this date (the section was confirmed as a whole on 2026-09-07);
  source: P0637
- 2026-10-18 (R-E25N5, R-TYWK4): the text records the open-after-download decision under "Local authority and trust
  between hosts" (only an explicit Cmd-click opens, checked against the shared list) as confirmed with the maintainer on
  this date (the section was confirmed as a whole on 2026-09-07); source: P0638.2, P0638.3
- 2026-11-12 (R-6ZMAP, R-E25N5): the text records the amendment under "Local authority and trust between hosts" that
  added image types to the default open list and exempted them from the settings warning as made at the maintainer's
  request on this date (the section was confirmed as a whole on 2026-09-07); source: P0638.3, P0638.6, P0638.7
- 2026-09-28 (R-1X954): the text records the decision under "Client hardening" as confirmed with the maintainer on this
  date (the section was confirmed as a whole on 2026-09-07); source: P0647
- 2026-10-02 (R-8EG9Z): the text records the decision under "Losing the connection to the helm" that the desktop app
  never involves a user-visible credential as decided on this date and still in force (the section was confirmed as a
  whole on 2026-09-07); source: P0658
- 2026-11-12 (R-2N7QS, R-8BYNK, R-97RYH, R-E2H8W, R-EYM56, R-F15FJ, R-HTCR3, R-J5DDH, R-K4T2F, R-KD04V, R-PT9X1,
  R-RPC8S, R-SWM7Z, R-TQH4R, R-YDC47, R-ZN7G5): the text records the decision under "Losing the connection to the helm"
  as decided by the maintainer on this date, and the paragraphs after it, up to the separately dated credential
  paragraph, spell out the window reset it calls for (the section was confirmed as a whole on 2026-09-07); source:
  P0648-P0657
- 2026-09-07 (R-C4076, R-D1QPV, R-EJJ1R, R-W3QEM): the decisions under "One GUI at a time" that the text does not date
  were part of the section confirmed as a whole; the subsection also holds decisions dated 2026-10-10 to 2026-11-26, so
  some of these may be later too; source: P0661, P0662, P0669
- 2026-10-10 (R-5NHH8, R-G9KB0, R-MJERP, R-YT23K): the text records the decisions under "One GUI at a time" about input
  that arrives before the screen updates as confirmed with the maintainer on this date (the section was confirmed as a
  whole on 2026-09-07); source: P0665
- 2026-10-21 (R-TSDZ2): the text records the last-write-wins exception under "One GUI at a time" as confirmed with the
  maintainer on this date (the section was confirmed as a whole on 2026-09-07); source: P0663
- 2026-10-22 (R-9VCZC, R-ZAXXN): the text records the default for a failed GUI save under "One GUI at a time" as decided
  on this date (the section was confirmed as a whole on 2026-09-07); source: P0664
- 2026-10-26 (R-2SRFP, R-C8Q6V): the text records the decision under "One GUI at a time" that GUI convenience state may
  lag as decided on this date (the section was confirmed as a whole on 2026-09-07); source: P0666
- 2026-11-12 (R-3CSGD, R-8TQGA, R-D7EJM, R-H8XBP, R-HCTK3, R-JF0J0): the text records the one-UI-at-a-time seat under
  "One GUI at a time" as decided by the maintainer on this date, replacing the best-effort support for several GUIs
  confirmed 2026-10-01, with the following paragraph on why the seat is enforced today (the section was confirmed as a
  whole on 2026-09-07); source: P0659, P0660
- 2026-11-21 (R-NX2GG, R-XRNS6): the text records the decision under "One GUI at a time" about controls still shown
  after their target changed as decided on this date (the section was confirmed as a whole on 2026-09-07); source: P0667
- 2026-11-26 (R-P2EH0, R-QH32R): the text records the arrow-key highlight exception under "One GUI at a time" as decided
  on this date (the section was confirmed as a whole on 2026-09-07); source: P0668
- 2026-09-07 (R-0S4WZ, R-15NM7, R-18PXT, R-6AS5M, R-B37QE, R-CD77R, R-CZJE4, R-DA72H, R-FEC0R, R-FW951, R-P0WHH,
  R-T4KQ6, R-YKTKW): the decisions under "Remote input, session defaults, and availability" that the text does not date
  were part of the section confirmed as a whole; the subsection also holds decisions dated 2026-10-01 to 2026-10-11, so
  some of these may be later too; source: P0670-P0674
- 2026-10-01 (R-HHDYN, R-RZ399): the text records the decision under "Remote input, session defaults, and availability"
  that removing the host is the remedy for a host that only crowds the views as confirmed with the maintainer on this
  date (the section was confirmed as a whole on 2026-09-07); source: P0675
- 2026-10-10 (R-JY959, R-NE2D6): the text records the two accepted effects of a hostile host under "Remote input,
  session defaults, and availability" as confirmed with the maintainer on this date (the section was confirmed as a
  whole on 2026-09-07); source: P0677
- 2026-10-11 (R-S4PS3, R-ZHA8A): the text records the denial-of-service acceptance under "Remote input, session
  defaults, and availability", with the hint-refresh spacing kept as a mitigation, as confirmed with the maintainer on
  this date (the section was confirmed as a whole on 2026-09-07); source: P0676
- 2026-09-07 (R-1X8AN, R-5ZTSZ, R-690V3, R-69EG5, R-8FMG8, R-8P7CR, R-8X4A5, R-AQTS5, R-E9WDY, R-FKDYP, R-H1T6N,
  R-JWNW2, R-NGMQG, R-SQK2W, R-TC54G, R-ZATXP): the decisions under "Ownership during cleanup and provisioning" that the
  text does not date were part of the section confirmed as a whole; the subsection also holds decisions dated 2026-09-28
  to 2026-11-10, so some of these may be later too; source: P0678.3, P0679, P0681-P0683, P0685, P0686
- 2026-09-28 (R-6GBV1, R-EQ4P1, R-X38E6): the text dates the rule under "Ownership during cleanup and provisioning" that
  the process keeping a terminal and its socket are an implementation detail, not an interface, to its confirmation on
  this date for the private tmux server earlier releases used (the section was confirmed as a whole on 2026-09-07);
  source: P0678.1, P0678.2, P0678.4
- 2026-10-10 (R-2CQ24, R-Y02XN): the text records the file-permission decision under "Ownership during cleanup and
  provisioning" as confirmed with the maintainer on this date (the section was confirmed as a whole on 2026-09-07);
  source: P0684
- 2026-10-22 (R-XEDC6, R-XV11R): the text records the decision under "Ownership during cleanup and provisioning" that a
  per-user shared program belongs to whichever started it first as confirmed with the maintainer on this date (the
  section was confirmed as a whole on 2026-09-07); source: P0680.1, P0680.2
- 2026-10-23 (R-91B8Y): the text records the decision under "Ownership during cleanup and provisioning" that the named
  buttons are examples as confirmed with the maintainer on this date (the section was confirmed as a whole on
  2026-09-07); source: P0680.3
- 2026-11-10 (R-XV11R): the text records the decision under "Ownership during cleanup and provisioning" that tmux pane
  jobs moved outside the session's groups may survive on scoped hosts as a decision of this date (the section was
  confirmed as a whole on 2026-09-07); source: P0680.2
- 2026-09-07 (R-SGY7M, R-T1YQK, R-WACKN): the decisions under "First-class harnesses" that the text does not date were
  part of the section confirmed as a whole; the subsection opens with a decision dated 2026-10-01, so these may be later
  too; source: P0688-P0689
- 2026-10-01 (R-RW2D3, R-X67KB): the text records the first-class harness decision under "First-class harnesses" as
  confirmed with the maintainer on this date (the section was confirmed as a whole on 2026-09-07); source: P0687
- 2026-09-07 (R-1664T, R-17698, R-1DB87, R-3EAYV, R-6HYTC, R-8VFFN, R-9AFPY, R-CVWH9, R-D1FSJ, R-GKP1N, R-GN80N,
  R-GX5EV, R-J5SR4, R-K0SBY, R-KX694, R-Q2R2Z, R-REZPK, R-RRYM6, R-S63TE, R-VE1SC, R-XQ4XS): the decisions under
  "Supported user environments" that the text does not date were part of the section confirmed as a whole; the
  subsection also holds decisions dated 2026-09-28 to 2026-10-22, so some of these may be later too; source:
  P0691-P0698, P0701, P0702
- 2026-09-28 (R-3EAYV): the text records the supported login shells under "Supported user environments" (bash and zsh,
  with Bash required for command launches, resume commands and wrapper prefixes, and the selected shell on PATH) as
  confirmed with the maintainer on this date (the section was confirmed as a whole on 2026-09-07); source: P0690
- 2026-10-10 (R-EF0DR, R-RKENV): the text records the refusal of unsupported configurations under "Supported user
  environments" (with a clear message, including the `$` program path and the `:` program folder refusals) as confirmed
  with the maintainer on this date (the section was confirmed as a whole on 2026-09-07); source: P0700
- 2026-10-11 (R-469DZ, R-CAKMB, R-K281D, R-NCW8M, R-QQNRA): the text records Farhelm's dedicated ownership of managed
  checkouts under "Supported user environments" as confirmed with the maintainer on this date (the section was confirmed
  as a whole on 2026-09-07); source: P0703.1, P0703.2, P0703.3, P0703.5, P0703.6
- 2026-10-14 (R-4MRGE): the text records the trust in the user's own configuration for copyable commands under
  "Supported user environments" as confirmed with the maintainer on this date (the section was confirmed as a whole on
  2026-09-07); source: P0699
- 2026-10-21 (R-AT4SS): the text records the acceptance under "Supported user environments" that the foreign-replacement
  guard does not extend inside `.farhelm-spares` as made on this date (the section was confirmed as a whole on
  2026-09-07); source: P0703.4
- 2026-10-22 (R-CNXHS): the text records the decision under "Supported user environments" that a checkout root reachable
  from more than one host is unsupported as confirmed with the maintainer on this date (the section was confirmed as a
  whole on 2026-09-07); source: P0704
- 2026-09-07 (R-AK428, R-BC7FK, R-EGY13): the decisions under "Supported host setup" that the text does not date were
  part of the section confirmed as a whole; the subsection also holds decisions dated 2026-09-28 to 2026-10-14, so these
  may be later too; source: P0709
- 2026-09-28 (R-CAMDZ, R-HNJRC, R-JHYJ3, R-PQN2N, R-TXR86): the text records the supported setup path under "Supported
  host setup" as confirmed with the maintainer on this date (the section was confirmed as a whole on 2026-09-07);
  source: P0705
- 2026-10-10 (R-5MX6K, R-7FE3N): the text records the `simple` service type decision under "Supported host setup" as
  confirmed with the maintainer on this date (the section was confirmed as a whole on 2026-09-07); source: P0708
- 2026-10-11 (R-FSTTT): the text records the decision under "Supported host setup" that switching to a best-effort setup
  during a panel run is best effort as confirmed with the maintainer on this date (the section was confirmed as a whole
  on 2026-09-07); source: P0707
- 2026-10-14 (R-8PRTJ): the text records the hand-edit exception under "Supported host setup" as confirmed with the
  maintainer on this date (the section was confirmed as a whole on 2026-09-07); source: P0706
- 2026-09-07 (R-07M6A, R-3YWFV, R-4AQ0Y, R-52R0D, R-7J8AC, R-DCB7K, R-DKVDX, R-FK99M, R-FT86W, R-G8EEG, R-GYJQN,
  R-H8QAW, R-HZP4G, R-JJ8B8, R-K25S1, R-Q1FGJ, R-XY671): the decisions under "Upgrade compatibility and client scale"
  that the text does not date were part of the section confirmed as a whole; the subsection also holds a decision dated
  2026-11-08, so some of these may be later too; source: P0710.1, P0710.3, P0711-P0717
- 2026-11-08 (R-W79B6): the text attributes the decision under "Upgrade compatibility and client scale" that a
  schema-version bump alone is not worth raising as potential data loss to the maintainer on this date (the section was
  confirmed as a whole on 2026-09-07); source: P0710.2
- 2026-09-28 (R-CH45P): confirmed when files left behind are not a leak; source: I0016.1
- 2026-10-05 (R-AZJV7): decided the interim acceptance of process-number reuse inside a short, bounded window; source:
  I0458.1
- 2026-10-10 (R-JZ3D1, R-Z9TZJ): decided that development tooling assumes a single-user machine, may signal a process
  number recorded in the same run, and may recognise its own files by naming convention, with the agent-screen capture
  tool still skipping author-name parts shorter than three characters; source: I0815.1, I0815.2, I0815.3, I0815.4
- 2026-10-11 (R-6HKFY): decided that a checkout runs one harness or tooling command at a time; source: I0816.1
- 2026-10-11 (R-DCCV6, R-S4PS3, R-ZHA8A, R-1A2AX): confirmed that denial of service of the helm or the desktop app by a
  malicious or arbitrarily broken host is accepted outright, superseding the host-isolation availability guarantee for
  such hosts; the existing hint-refresh spacing was kept as a mitigation, and the old implementation spec's
  supervisor-nonresponse examples were written not to narrow the acceptance; source: P0676.1, P0676.2, P0592.1, I0015.1
- 2026-10-20 (R-NVVVC, R-7NVTN): confirmed cleanup on quit as the default fix for leftovers, with start-up sweeps, crash
  sweeps and inter-process locking only by approval; source: I0017.1, I0017.2, I0017.3
- 2026-12-13 (R-JZ3D1): added the agent records tool and the plans tooling to the list of development tooling covered by
  the single-user-machine allowance, matching how both already operate; source: maintainer review of the
  `records-tool-fixes` plan
- 2026-12-13 (R-3BX7G): widened the supervisor-wire manual read list to include the helm's sessions CONTRACT and the
  desktop app's direct-agent CONTRACT and INTERNALS for direct-agent stream changes, matching the automatic routing in
  `CONTRACT/index.md`; source: maintainer review of the `acp-viewer-step-order` plan
- 2026-12-13 (R-4G1V6, R-52Y2H, R-FN3SH, R-RAVMJ, R-XYM7C, R-GTD84, R-D49ES, R-HXPNJ, R-MSEN9): confirmed that an
  explicit opt-in configuration export with credentials included is the one exception to Settings never returning saved
  secrets (catalog credentials, the ntfy token and the Tensorlake API key); that configuration export and import are
  desktop-UI operations only, never reachable by supervisors or the agent CLI, with an export excluding installation
  identity and secrets by default and an import validating untrusted bundles in a private temporary directory before
  touching live state; and that a configuration import always asks, is never skipped by Skip session confirmations, and
  authorizes only the exact inspected bundle digest; source: planning questions page of the `config-export-import` plan
- 2026-12-13 (R-AP3N5): confirmed giving configuration export and import a dedicated **Export & import** Settings
  section under General, always listed with this helm as its scope, rather than placing it under App, which stays
  limited to an active desktop updater; the same change reconciled the rule with the shipped **Custom agents** group;
  source: planning questions page of the `config-export-import` plan
- 2026-12-20 (R-AP3N5) The maintainer confirmed in the `voice-dictated-prompts` plan that **Voice** belongs under
  **General** in Settings, between **Terminal** and **Notifications**.
- 2026-12-19 (R-GTD84, R-CC2S1, R-NQMYN, R-MXNY1): in the `ssh-host-outbound-tunnels` plan the maintainer confirmed that
  an ordinary SSH host's outbound tunnels grant access to services from the helm's machine. Saving checks the
  installation identity and adoption clears the grant. Export leaves it behind unless the user opts in separately after
  seeing what the host can reach on the new machine. Import validates carried mappings and replaces the destination's
  lists even when the file carries none.
- 2026-12-19 (R-VH1YW, R-Z8SP5) The maintainer confirmed in the `new-terminal-button-placement` plan that New terminal
  follows the last tab while tabs fit. Pinning it across the empty space had kept a second click from closing the tab
  just opened. Instead, that tab ignores pointer closes until the pointer leaves it once. Keyboard access stays
  immediate.
- 2026-12-24 (R-Z8SP5): the maintainer decided that the second click of a double-click closes no further tab while
  session confirmations are skipped, and that slower deliberate clicks still close tab after tab. This adds to the
  2026-12-19 confirmation of when a new tab's close button takes the pointer. Source: triage outcome
  `second-close-click-ends-next-tab.md`, executed by the `questions-need-a-fresh-click` plan.
- 2026-12-24 (R-Z8SP5): by the maintainer's decision to ignore stray input everywhere, a second press on a tab's close
  button no longer asks its question again. That the press is ignored, rather than closing the question, was the plan's
  choice; the outcome allowed either. Source: triage outcome `second-press-on-tab-close-stacks-question.md`, executed by
  the `tab-closes-ask-and-report` plan.

- 2026-12-19 (R-K9KZ9): the maintainer confirmed that Claude Code should send a fixed placeholder to tokenless endpoints
  on recipe and SSH hosts, accepting that these endpoints must ignore the bearer header. Claude Code 2.1.353 refused
  turns with an empty token. Source: planning of claude-tokenless-endpoint.

- 2026-12-19 (R-0QQ0X, R-N0VYH, R-HXPNJ, R-CR7XB, R-CCZG5, R-WK9P2, R-HE14H) In the `disposable-billing-safe-stop`
  planning questions the maintainer confirmed that Stop and suspend excludes only the clicked session's fresh Running
  status from the activity check. Skipping session confirmations skips only the tab question there. Both incomplete
  cleanup and a failed Suspend after Stop offer Suspend with a fresh activity check. The sandbox toolbar reads Stop and
  suspend (Stop & suspend when narrow). While suspended, the toolbar and row menu keep that action visible but disabled
  beside Resume.

- 2026-12-21 (R-BDE4P, R-RK2HF, R-X40DV, R-QRKZW) In the `recipe-place-readiness` plan's “Maintainer decisions” the
  maintainer chose to hide sizing where it doesn't apply. A base that supports both providers still requires a size.
- 2026-12-21 (R-X40DV, R-B0KFE, R-BVTTT) In `launcher-recipe-build`, the maintainer allowed an explicit, billed Build
  and Retry in New sandbox, with the draft kept throughout. Before that the launcher only said **No snapshot yet** and
  the build was in Settings alone. A build still never selects a recipe, launches, or starts from an implicit submit,
  templates, Clone or an agent request.
- 2026-12-21 (R-CTE70, R-E733N, R-XVXMX) In `launcher-recipe-build` the maintainer asked for the wait after a build to
  be explained. The plan does it before launch from the projected work, and while it runs in the progress pill, with the
  step's message and reason. The pill already named the step but cut its reason off at the pill's edge and left the
  message out. Preparing stays the provider's own step, with no action of its own.
- 2026-12-21 (R-3PHWN, R-MGEX3, R-X40DV, R-QRKZW) In the `recipe-maintenance` plan's “Maintainer decisions” the
  maintainer chose editable labels beside fixed names. The request's alternative was to retire a name explicitly before
  changing the key, which hosts, launch templates and recent setups refer to.
- 2026-12-21 (R-M101V, R-S8BCN) In the `recipe-maintenance` plan's “Maintainer decisions” the maintainer chose to show
  the known hosts before Delete and every host that uses the recipe when Delete is refused, accepting that the list
  shown beforehand can lag.
- 2026-12-21 (R-1Q83D) In the same plan the maintainer chose that saving a smaller disk only saves, and that Rebuild
  snapshot is offered separately afterwards, so that Save never spends money.
- 2026-12-24 (R-EF4P7): the maintainer decided that dictation tells a screen reader when it starts to listen, with the
  running clock left out. Until then the state was only exposed, so nothing said when to speak. The cancel hint was part
  of the state's words and is now announced on its own, because the hint goes away when a tap is released and the state
  would have been announced a second time. The detail also has the reason on a kept recording's bar announced. The
  maintainer was not asked about that: an error that ends a recording with audio shows there instead of in the pill.
  Source: the triage outcome `trailing-voice-overlay-readiness-missing-aria-live.md` and the
  `screen-readers-hear-changes` plan.
- 2026-12-24 (R-E733N): the maintainer approved the wording that a slow launch's status, each new step and each new
  explanation is announced once, never the seconds or a step's message. The rule already promised the announcement, but
  the code relied on the status role, which announces nothing. An explanation is announced apart from its step, so that
  a new one does not repeat the step. Source: the triage outcome `danger-banner-and-alerts-not-announced.md` and the
  `screen-readers-hear-changes` plan.
- 2026-12-24 (R-EDBS2): the rule now says that each failure line in an upload strip is announced. The maintainer was not
  asked: the triage outcome was recorded because R-2ZY9Q already promised the announcement, which the status role never
  made. A refusal beside a direct agent's prompt was not part of the outcome and stays readable only. Source: the same
  outcome and plan.
- 2026-12-26 (R-X40DV, R-9BKQW): in the `launcher-focus-and-custom-id` plan the maintainer chose to keep **Open Settings
  → Recipes** in New sandbox when the Settings button that held focus goes away, and return to **Cancel** elsewhere. The
  nearest control could start a billed build or launch on another Enter.
- 2026-12-26 (R-WVMVV, R-FVC4K, R-6W088, R-ZZXEG): in the `template-validation-and-stacking` plan the maintainer
  approved letting agents remove a template's model, effort, permissions and initial prompt on edit. Switching agent
  types can leave any of the four unusable, and an agent cannot recreate a template whose command text the listing
  withholds. The maintainer also approved refusing writes that fail the save checks even from agents taught by an
  earlier release that the writes worked.
- 2026-12-26 (R-V8Z4G, R-RWJSJ, R-6W088, R-ZZXEG, R-D3FC0, R-8AECG): the maintainer chose "Refuse and explain" in
  `host-option-silently-drops-template-sandbox.md`. An agent following the retry advice could supply a host and silently
  bypass the sandbox or container. A later template may still deliberately replace an earlier destination.
- 2026-12-26 (R-GGHZ4, R-VBXRE, R-DSP39, R-XR5J9, R-RWJSJ): the maintainer approved an exception to "later wins" in the
  `template-validation-and-stacking` plan. Stacking a start command and a resume command could lose a YOLO warning in
  either order. A template's "not YOLO" cannot speak for a command it leaves in place, and a command supplied without an
  answer cannot borrow an earlier "not YOLO". That includes a command supplied under a custom declaration, since a later
  template can switch back to a built-in agent. An explicit answer in the form or a flag still covers both commands.
- 2026-12-26 (R-HC4R4, R-6W088, R-ZZXEG): in the `template-validation-and-stacking` plan the maintainer approved
  requiring a YOLO answer even when a new template supplies only a resume command. The maintainer also approved applying
  both this refusal and the stacking rules to agents taught by earlier releases. A launch they expect to run can now be
  refused for a missing answer, or count as YOLO despite a later template's "not YOLO".
- 2026-12-26 (R-WVMVV, R-4BFBR): the maintainer chose to direct the user to edit the existing template in Templates. An
  agent following the advice to delete and recreate it could lose both commands, since its listing omits their text.
  Source: triage outcome `agent-advised-to-delete-unreadable-template.md`.
- 2026-12-28 (R-4BFBR): The maintainer made one exception for adding a start or resume command to a template whose
  choices imply an agent launch. There is no hidden command to lose. Tell the caller to delete and recreate it and
  explain that deletion clears shortcuts. Keep the in-place advice for templates with hidden commands.
- 2026-12-26 (R-JAC03, R-8X97J, R-FB2G4, R-KQFHG) A template naming just an agent could reuse YOLO and a wrapper from
  earlier launches. In the `fresh-template-base` plan the maintainer confirmed that every direct shortcut starts with
  intrinsic defaults for every field, including this machine, the destination's home, the agent's own permission mode
  and no wrapper. This applies before the first template in a sequence too. Inside the launcher the sequence edits the
  visible draft.

## Durability and upgrades

- 2026-10-10 (R-XJFA6, R-5CAC5): confirmed that the cleanup and resume rules cover single ordinary failures, accepting
  the listed outcomes of an exactly timed supervisor crash or two coinciding rare faults when they are of the "the
  process on the remote host got killed" kind, while lasting damage such as a corrupted database stays never accepted;
  source: P0229.1, P0229.2
- 2026-10-14 (R-45469, R-4884P, R-5Z6TC, R-5BT61): confirmed that files saved by downloading a file path from a
  session's terminal, and managed checkouts, need not survive a power loss or system crash, even right after an
  operation reports success; the same decision limited the exemption to those two, left critical state under its
  existing contracts and kept the prohibitions on lasting damage; source: P0593.1, P0593.2, P0593.3, P0593.4
- 2026-11-08 (R-W79B6): the maintainer decided that a schema-version bump on its own, where older releases merely refuse
  the newer data and nothing is lost, is not worth raising as potential data loss; source: P0710.2
- 2026-12-08 (R-W0R12): decided that Restart of an interrupted session starts on one click, with no confirmation, since
  Restart asks only about a working agent, settling the open question between P0432.6 (an agent restarts or is replaced
  only when the user chooses and confirms) and I0431.2 (the interrupted card's Restart starts without confirmation);
  source: resolved on the maintainer's behalf 2026-12-08, at their request, as a question needing no product judgment
- 2026-12-08 (R-GYJQN): the maintainer approved a third recorded backend kind, the agent host of a directly integrated
  agent, beside tmux and the terminal host; source: maintainer decision 2026-12-08, on the planning questions page of
  the `directly-integrated-harnesses-acp` plan
- 2026-12-09 (R-6D400): the terminal host wire trigger began to cover agent hosts and their checkpoints, since an agent
  host outlives releases the same way and shares the terminal host's connection frames; its title became "Concern
  trigger: terminal and agent host wire" to match. The supervisor's fixed lifecycle codec (`hosts/lifecycle.rs`), which
  holds the stop bytes both kinds share, joined the paths of both host wire triggers in `CONTRACT/index.md`; source: PR
  1 of plan directly-integrated-harnesses-acp and its third review.
- 2026-12-13 (R-QQQV3, R-CVE73): the maintainer retired the two notification-resolution skew gaps. R-QQQV3 described a
  newer helm connected to a supervisor from before notification resolution (added without a protocol bump while the
  protocol was 43), and R-CVE73 an older helm or UI showing resolved notifications as unresolved; a helm now refuses
  every supervisor on another protocol version (R-AF6SM), and the desktop app embeds its own helm (R-D81RN), so neither
  pairing can connect any more; source: the maintainer's planning answers of 2026-12-13 for the `spec-text-accuracy`
  plan (triage outcome `trailing-spec-text-product-parts.md`).

retired: R-QQQV3

retired: R-CVE73

- 2026-12-13 (R-2DFP2): the maintainer approved, word for word, saying that every legacy session's interrupted card
  offers Replace with in place of Replace, whether or not it can also offer Restart, matching R-2RVX3, R-EY4Z6 and the
  shipped card. Until then the rule named only a legacy session that cannot restart, which read as if a resumable one
  kept plain Replace; source: the maintainer's planning answers of 2026-12-13 for the `retired-cursor-polish` plan
  (triage outcome `trailing-cursor-recovery-rule.md`)
- 2026-12-17 (R-Q1FGJ, R-52R0D): the maintainer approved raising the upgrade floor from v0.23.0 to v0.39.0, so that the
  supervisor's startup step that turned off an older release's private tmux server, and the Linux host Add and Update
  step that removed the bundled tmux copy, could be removed; v0.39.0 is the release whose update ended the old tmux
  terminals and attempted to remove that copy, so neither step has work left on an installation at or above it (a copy
  whose removal failed then is unused by Farhelm, which the maintainer's TODO entry for this step called harmless). An
  installation from v0.23.0 through v0.38.x steps through v0.39.0 or reinstalls; source: the maintainer's planning
  answers for the `remove-remaining-tmux-remnants` plan
- 2026-12-24 (R-X1JQC, R-RGH57): the maintainer decided that the promise that sessions outlive the app and its
  connections names a second exception beside the idle sandbox: a Linux host whose account does not linger, where the
  system may end the sessions at the account's last logout. R-RGH57's wording follows. The loss itself comes from
  systemd's documentation and a project script and was not observed, hence "may"; source: triage outcome
  `refused-linger-setup-hides-session-loss.md`, "Always show it or say so".
- 2026-12-24 (R-8A4M7, R-X1JQC): the maintainer chose "Warn, and offer a button that keeps sessions running after
  logout" for a container host whose account does not linger. The requirements confirmed on 2026-09-07 stay as they are:
  requiring lingering too, one of the finding's proposals, would have refused hosts that work today. The check never
  turns it on by itself because it runs whenever New session opens; source: triage outcome
  `container-host-without-lingering-loses-sessions.md`, "Always show it or say so".
- 2026-12-24 (R-APDPJ): the maintainer decided that no image Farhelm built can be a recipe base, not only a prepared
  one: Farhelm may clean the image up later, and the recipe's next build would then fail. An image the user built on top
  of one inherits the label and is refused with it. The maintainer approved the wording the same day; source: triage
  outcome `recipe-accepts-farhelm-software-image-base.md`, "Fix all, and let a container host's address change".
- 2026-12-24 (R-DNXMR, R-TV9YX): the maintainer decided that a leftover containers list that fails names the container
  host that failed or did not answer. Showing results per host instead was the alternative not taken. The maintainer
  approved the wording the same day; source: triage outcome `unreachable-host-hides-all-leftover-containers.md`, "Fix
  all".
- 2026-12-24 (R-DNXMR, R-TV9YX): the maintainer decided that the leftover containers list names the hosts it did not ask
  instead of saying "None found". Rereading the list when the host checks finish, or asking hosts on record without
  waiting for a check, were the alternatives not taken. The maintainer approved the wording the same day, and "was seen
  working" was then narrowed to the latest check since Farhelm started, the case the outcome describes; source: triage
  outcome `leftover-containers-falsely-none-found.md`, "Fix them all".
- 2026-12-24 (R-DNXMR): the maintainer decided that the reason a leftover container's Delete failed goes once a later
  listing shows the container gone, and approved the wording the same day. The rule confirmed on 2026-09-07 kept it for
  the whole Settings opening, so it stayed beside a list that no longer had the container. Dropping it on Refresh was
  the simpler alternative not taken: a refused container has no other sign in the list; source: triage outcome
  `leftover-cleanup-message-never-clears.md`, "Fix them all".
- 2026-12-24 (R-4S0RT): the maintainer decided that a compact session row also says that its environment is being
  deleted or that the deletion failed, and approved the wording the same day. It adds to the text approved on
  2026-12-13. Until then a compact row said only "Host being deleted", also after a failure that waits for Retry;
  source: triage outcome `compact-row-hides-failed-environment-delete.md`, "Fix them all".
- 2026-12-24 (R-HH78C): the same decision for containers, whose session rows now have this in their own rule; source:
  triage outcome `compact-row-hides-failed-environment-delete.md`, "Fix them all".
- 2026-12-26 (R-AJ1SR, R-19PR4, R-HH78C, R-0Z07M, R-6ZWQB) A whole-sandbox or whole-container Delete that fails after
  its 20-second reply now puts the reason in the notices bell. Before, the reason was only in the helm's log unless the
  environment was already sealed, which R-AJ1SR called an accepted gap. The 2026-09-07 confirmation covered the
  container rules. The request was the TODO entry on late failures of deleting a whole sandbox or container, plan
  `delete-trash-and-bell-notices`.
- 2026-12-24 (R-1Q83D): the maintainer decided that a container host's recipe line and the launcher warn when the
  recipe's base or packages changed since that host's image was built. Stating in the spec that containers give no such
  warning was the alternative not taken. The maintainer approved the wording the same day; source: triage outcome
  `container-recipe-ready-after-edit.md`, "Fix them all".
- 2026-12-26 (R-3B3G0, R-GF2WF) In `container-host-and-lifecycle-follow-ups` (#6774), the maintainer approved one
  exception to the automatic start. Once the helm knows of a seal, a stopped container stays stopped and both containers
  and sandboxes refuse Suspend and Resume, even after a failed deletion or a helm restart. The maintainer accepted that
  starting may be how the helm learns of a seal, and that a failed whole-environment Delete without a known seal leaves
  the ordinary lifecycle available.
- 2026-12-24 (R-3B3G0): the maintainer decided that a stopped container starts by itself, and offers Resume, whenever
  its container host's Podman answers, also while Farhelm is not connected on that host. Until then both waited for that
  connection, and no reason for the wait was on record. Keeping the wait and recording a reason was the alternative not
  taken. The maintainer approved the wording the same day; source: triage outcome
  `stopped-container-waits-for-host-farhelm.md`, "Fix all, and let a container host's address change".
- 2026-12-24 (R-3B3G0): the maintainer decided that an automatic start refused because the container's host was busy is
  not the one attempt, so the next status check tries again. Before, the refusal used it up. The maintainer approved the
  wording the same day; source: triage outcome `container-auto-start-spent-on-busy-host.md`, "Fix all, and let a
  container host's address change".
- 2026-12-24 (R-S6JK2, R-RZVT2, R-X4H7J): the maintainer decided that Uninstall asks for containers and recipe images
  before it does anything, with the same refusal Remove gives. Before, that was found only at the last step, after
  Farhelm was gone from the host. The maintainer approved the wording the same day; source: triage outcome
  `uninstall-ignores-containers-until-last-step.md`, "Fix all, and let a container host's address change".
- 2026-12-24 (R-S6JK2, R-KWVGX, R-ZXKT0, R-G12EN, R-RKE1Q, R-17698, R-48RSY): the maintainer decided that the address of
  a host with containers or recipe images can change once Farhelm has confirmed that the new one reaches the same
  machine and account. Before, the address could not change at all, so a machine with a new name could only be used
  after deleting everything on it, which Farhelm could no longer reach. Asking for a needed sign-in in the app instead
  of sending the user to a terminal was the planner's choice. The maintainer approved the wording the same day; source:
  triage outcome `gone-container-host-cannot-be-removed.md`, "Fix all, and let a container host's address change".
- 2026-12-24 (R-9AFPY): the maintainer extended the approval of 2026-12-19 to the sign-in for that new address: SSH's
  own error text shows in the app after a question, and stays out of logs, saved data and replies to agents; source:
  maintainer decision 2026-12-24.
- 2026-12-24 (R-S6JK2, R-KWVGX, R-H69T6, R-APDPJ, R-RZVT2, R-NJ35R, R-MXNY1, R-09A25, R-N7GHQ, R-4PAGG, R-YNKQ8): the
  maintainer decided to add **Forget this host** for a container host whose machine is gone. Before, Farhelm refused to
  remove such a host for ever, and deleting its recipes and importing a configuration stayed blocked with it. The
  maintainer also decided to offer it for a machine that answers without proving that it is the recorded one, although
  that machine may still be running, and approved the wording the same day; source: triage outcome
  `gone-container-host-cannot-be-removed.md`, "Fix all, and let a container host's address change", and maintainer
  decision 2026-12-24.
- 2026-12-24 (R-42X20): the maintainer accepted that containers dropped this way keep the credentials Farhelm gave them,
  since nothing is sent to that machine. The question tells the user to revoke them; source: maintainer decision
  2026-12-24.

## Cleanup on quit

- 2026-10-20 (R-NVVVC): a plan to reclaim the partial files that a desktop download interrupted by Quit leaves in
  Downloads grew a per-download lock, then blocked over directories written by older builds that the lock could not
  classify, when the app could have removed its own downloads' staging directories as it quit. This led to the
  cleanup-on-quit rule; source: I0018.2
- 2026-10-11, 2026-10-24, 2026-10-31 (R-7NVTN, R-1172X, R-RNNTW, R-5CNBG): the approvals of the installer's start-up
  sweep of a killed run's leftovers, the supervisor's start-up sweep of unknown or superseded launch marks, and the
  desktop app's `desktop-supervisor.json` ownership marker are recorded in
  `spec-lore/crates/farhelm-supervisor/src/installation/HISTORY.md`; source: I0736.11, I0747.6, I0745.5.
- 2026-12-08 (R-7NVTN, R-45HRB): the maintainer approved a start-up reclaim of orphaned agent hosts, mirroring the
  terminal-host one (R-AVBFC, R-ZS4XF): safe when the database went backwards, and leaving alone any host it cannot read
  (R-3PDFZ); before it, R-7NVTN's approved start-up sweeps covered terminal hosts only; source: maintainer decision
  2026-12-08, on the planning questions page of the `directly-integrated-harnesses-acp` plan
- 2026-12-09 (R-7NVTN): the maintainer limited the rule to the user-facing product, so maintainer tooling no longer
  needs a case-by-case approval for its locks or sweeps; the rule came from a desktop-app cleanup problem and had been
  read as covering tooling only because it sits in the repository-wide principles; source: the maintainer's instruction
  of 2026-12-09.
- 2026-12-13 (R-7NVTN, R-AVBFC, R-SC37A, R-CH45P): the maintainer scoped R-7NVTN's approval list to additions since the
  policy took effect on 2026-10-20, rather than enumerating every older mechanism with its basis. The start-up cleanups
  and inter-process locks module contracts specify on their own (attachment reconciliation, repository-cache sweeps and
  flocks, spare-claim and build-artifact cleanup, trash startup recovery, launch-spec cleanup, the state-directory and
  installation locks) stay in place, named as pre-existing in the rule's detail. The approved wording's date split is
  not exact: spare-claim and build-artifact cleanup (R-X4J3N, R-RAZEW, R-M3R89) landed on 2026-10-21 and trash startup
  recovery (R-NB8H4) on 2026-11-07, after the policy, while the installer's leftover sweep (R-1172X), listed as approved
  since the policy, was approved on 2026-10-11. Reload's ending of a superseded agent terminal host (R-SC37A) joined the
  post-policy list, and R-AVBFC stopped calling the startup reclaim the one start-up cleanup for terminal hosts. A
  review had found the list incomplete against those module specs; source: the maintainer's planning answer of
  2026-12-13 for the `spec-text-accuracy` plan (triage outcome `trailing-startup-sweep-approval-list-incomplete.md`).
- 2026-12-13 (R-7NVTN): the maintainer confirmed keeping the two post-policy start-up cleanups (spare-claim and
  build-artifact cleanup, and archived-checkout trash startup recovery) allowed and reworded R-7NVTN to drop the inexact
  2026-10-20 date split: existing module-specified cleanups and locks stay allowed as examples, case-by-case approvals
  stay listed without a cutoff date, and adding or widening any start-up sweep or inter-process lock still needs
  approval for the specific case; exact dates stay in this history; source: maintainer review of the
  `spec-text-accuracy` plan.

- 2026-12-26 (R-7NVTN, R-CKFZJ): During planning for `durable-launch-records-and-force-delete` the maintainer approved
  clearing host launch records before reload when the file name identifies another boot of this host. A power loss could
  leave a record unreadable and prevent Delete long after the reboot ended everything the record named.

## Process cleanup

- 2026-12-26 (R-A2RY0, R-W1MDY) In planning `durable-launch-records-and-force-delete`, the maintainer approved a narrow
  exception to the 2026-09-28 cleanup decision. The user may accept that an untracked shell or host process behind an
  unreadable launch record keeps running after the row goes. Force-delete must still confirm cleanup through the scopes,
  the marker sweep and every host Farhelm can identify.

- 2026-09-28 (R-EWWP0, R-3MGAF, R-MMTRR): confirmed that on launches and tabs without a scope, a detached process that
  hides or overwrites its environment (a non-dumpable `ssh-agent`, a setuid program, a daemon that rewrites its process
  title) survives Stop and Delete, that a create retried after a crash that lost the terminal may launch again beside
  the first attempt's detached processes, and that these are accepted limits of such hosts; source: P0225.2, P0225.3,
  P0225.4
- 2026-12-26 (R-WJ1HG) In planning `restart-and-teardown-follow-ups`, the maintainer authorized keeping a Podman warning
  in a failed Delete's error and in the kept session's notifications, except that environment destruction skips the
  notification. This replaces the 2026-12-24 triage decision on `failed-delete-drops-podman-warning.md` to leave those
  warnings lost.
- 2026-12-26 (R-TMNM3) In planning `restart-and-teardown-follow-ups`, the maintainer authorized closing the session's
  hosts when the Linux manager confirms every failing scope is loaded and the sweep finds only other users' processes.
  Delete must still confirm both the processes and the scopes gone after the hosts end.
- 2026-09-28 (R-A2RY0, R-TMNM3, R-M2CHK, R-WJ1HG): confirmed that an operation whose cleanup Farhelm cannot confirm
  fails visibly instead of reporting success, judged under every mechanism used, with processes Farhelm cannot identify
  not failing it and a Podman stop it cannot confirm falling back to process cleanup; source: P0228.1, P0228.2, P0228.3,
  P0228.4
- 2026-10-22 (R-XEDC6, R-XV11R): confirmed that a per-user shared program (the user's tmux server, an ssh ControlMaster)
  belongs to whichever agent or tab started it first and ends with it, and that Farhelm does not sort a shared server's
  work from the user's; source: P0680.1, P0680.2
- 2026-10-23 (R-91B8Y): confirmed that the buttons named for shared programs are examples: whatever tears down an agent
  or tab as the user sees it ends what it started first; source: P0680.3
- 2026-11-08 (R-YQ043, R-V41AF): confirmed scope-only cleanup for scoped launches and tabs, trading the machine-wide
  sweep for cost, and the conditions under which the sweep is omitted; source: P0224.2, I0456.27
- 2026-11-10 (R-WYGMZ, R-XV11R): decided that on scoped hosts, jobs a user-run tmux moves out of the session's scopes
  may survive lifecycle cleanup while the tmux server inside the scope ends; source: P0224.4, I0456.28, P0680.2
- 2026-12-12 (R-VWAAM, R-SB991): a directly integrated agent has no terminal, so on a launch with no scope its tree was
  reached only through markers, which its agent host's child does not carry. R-VWAAM's summary and detail now name that
  child beside the session's terminal, reached from its pinned identity, and say that a host never read to pin its child
  gives no root; both rules cite tests with unmarked, hangup-ignoring direct-agent trees under Stop, Restart and Delete;
  source: triage of `trailing-direct-agent-missing-child-sweep-root`, plan agent-run-cleanup, PR 04, and its review.
- 2026-12-24 (R-A2RY0, R-NDD3T, R-158VX): decided that a create that fails and cannot confirm its cleanup fails visibly
  and keeps its session, so that a later Delete can retry, instead of dropping the session over a process that may still
  run. R-A2RY0 now names failed creates. R-NDD3T and R-158VX, last widened together on 2026-12-10, now say that Error
  also covers a session kept after such a failure, whether or not its program had started; source: the maintainer's
  decisions of 2026-10-02 and 2026-10-11 in the `TODO.md` entry "Require a systemd user manager on Linux, with no
  fallback", plan `failed-create-keeps-session`.
- 2026-12-23 (R-TMNM3, R-A2RY0): decided that Delete checks for the user manager again before it goes ahead without
  looking for scopes, and that it goes ahead on the process sweep when that check finds definitely no manager and no
  scope is recorded. R-TMNM3, confirmed on 2026-09-28 without exceptions, now names the gap this leaves, and R-A2RY0
  lists it. Refusing there would have kept a session an earlier release started without a scope undeletable for as long
  as its host's manager is broken; source: the maintainer's decision of 2026-10-02 in the `TODO.md` entry "Require a
  systemd user manager on Linux, with no fallback" and planning answers of 2026-12-23, plan `require-systemd-linux`.
- 2026-12-23 (R-CEY1Z): decided that Restart on Linux is refused before it stops anything when the host has no usable
  systemd user manager. Restart had stopped the agent and then started the new one without a scope. The maintainer
  counts such a host as broken, not as a mode to adapt to, so there is no standing warning about it either: the refusal
  is where the user meets it. Same source.
- 2026-12-23 (R-CEY1Z, R-FNKWQ, R-5TGQN): decided that new sessions and terminal tabs on Linux are refused in the same
  way, which ends the last way to start anything there without a scope. Starting the supervisor by hand no longer helps
  on a host without a user manager, so R-FNKWQ stops promising a working host there, and setup, which used to send the
  user down that path (R-5TGQN), says what to fix instead. Same source.
- 2026-12-23 (R-VWAAM, R-3MGAF, R-MMTRR, R-A2RY0, R-M2CHK, R-XEDC6, R-SQN98, R-1S92G): "unscoped" on Linux now means
  only what an earlier release started without a scope. The limits themselves, and the earlier confirmations that accept
  them, stand; what this replaces is that they also covered new launches and tabs on a Linux host without a usable user
  manager. Same source.
- 2026-12-24 (R-VWAAM): asked whether to close the remaining gaps where something is left running, the maintainer
  decided "Close them all". Unscoped cleanup used to leave other users' processes out, so an agent or a tab started
  through `sudo` was reported stopped while it ran on. The sweep now follows such processes and fails while one runs.
  Farhelm may not end them, so the user does, on the host. Source: triage outcome
  `unscoped-stop-misses-sudo-processes.md`, plan `agents-start-behind-wrappers`.
- 2026-12-24 (R-TMNM3, R-A2RY0, R-TC54G): a Linux host mounted with `hidepid` hides other users' processes, so there a
  program under `sudo` still reads as gone. Asked whether cleanup may keep missing it for sessions an earlier release
  started without a scope, the maintainer decided "Accept it as a named gap". Source: planning question of
  `agents-start-behind-wrappers`.
- 2026-12-24 (R-TC54G, R-6EZDQ): the maintainer decided that a sweep passes over the supervisor running it, and that on
  Linux stopping a session's scope still ends a supervisor started inside it. Until then the sweep had no protected
  process at all, and a supervisor the desktop app started from inside a session could be stopped or frozen by that
  session's Stop or Delete; source: planning answer `service-spares-itself`, plan `app-starts-and-explains`. The same
  answer accepts that a supervisor the desktop app started from inside a session for another state directory outlives
  that session once the app has exited, because it carries no session marker.
- 2026-12-26 (R-CEY1Z): the maintainer chose to ask systemd to leave surviving processes running after a memory kill. A
  compiler running out of memory could otherwise take the agent with it. Support for the property remains optional so
  older hosts can still start sessions. Source: triage outcome `memory-kill-ends-whole-session.md`.

## Security

- 2026-09-28 (R-1X954): confirmed that the desktop app is held to a high bar, with proportionate hardening wanted;
  source: P0647.1
- 2026-10-01 (R-R70J7): confirmed that the user's SSH config governs reaching and authenticating to a host only, and
  that Farhelm's own ssh connections disable forwarding and override remote and local commands; source: P0560.3
- 2026-10-02 (R-8EG9Z): decided that the desktop app never involves a user-visible credential, later restated as still
  in force; source: P0658.1
- 2026-10-10 (R-07RYQ, R-ZTSHZ): confirmed that host-supplied text shown outside a terminal is escaped, and that
  compared identity labels also show spaces visibly; source: P0637.1, P0637.2
- 2026-10-10 (R-2CQ24, R-Y02XN): confirmed good permission practice for files Farhelm creates, without defence in depth
  against a broad umask; source: P0684.1, P0684.2
- 2026-10-14 (R-4MRGE): confirmed that copyable commands trust the user's own host names, SSH destinations and state
  directory path, never remote-supplied text; source: P0699.1
- 2026-12-08 (R-XJC7V): the maintainer decided that an explicit Tensorlake Add probe may create Farhelm's missing SSH
  key, provided the UI signals that it does, settling the open question between P0560.2 (the key is generated only when
  the user asks for it in Settings) and I0633.2 (an add probe ensures the key exists); the Add dialog does not signal
  it, a gap the maintainer chose not to close proactively; source: maintainer decision 2026-12-08
- 2026-12-08 (R-07RYQ, R-TVR0D): reconciling R-07RYQ with the direct-agent surface, the maintainer's 2026-10-10
  confirmation that host text outside a terminal is escaped was applied to a directly integrated agent's surface in
  full: its controls and its transcript (the agent's prose and diffs) are escaped, and only raw PTY terminal output
  stays exempt, since the surface is Farhelm's own drawing of the agent's protocol rather than a program's display;
  source: maintainer decision 2026-12-08, on the planning questions page of the `directly-integrated-harnesses-acp` plan
- 2026-12-09 (R-07RYQ, R-Z6HX9): added to R-Z6HX9's detail, the direct-agent rule on copy, that a copy of a directly
  integrated agent's surface holds the escaped text it drew, citing R-07RYQ, rather than to R-07RYQ's detail, whose
  summary carries no copy promise; source: maintainer decision 2026-12-08, approval 19 ("WYSIWYG copy", "full R-07RYQ
  escaping"), with approval 13, on the planning questions page of the `directly-integrated-harnesses-acp` plan
- 2026-12-13 (R-NBT3T): the maintainer approved restating the plain-HTTP ntfy gap: Settings accept any HTTP server URL
  without restricting it to private addresses or warning, so any server saved there receives alert contents and the
  token without TLS; the rule had described the allowance as one for a private ntfy server; source: the maintainer's
  planning answers of 2026-12-13 for the `spec-text-accuracy` plan (triage outcome
  `trailing-spec-text-product-parts.md`).
- 2026-12-19 (R-BN9KY): The maintainer confirmed that Farhelm must protect the secrets it manages even when the sender
  has local authority. The possibility that a script or user file might echo sensitive text does not justify hiding
  ordinary operational errors. Cross-session and agent CLI restrictions still apply. Source is decision 1 of the
  redaction-audit plan.

- 2026-12-19 (R-MX8V1, R-V1HRE, R-DP4DG, R-X654M): The maintainer approved extending recipe-style outbound tunnels to
  ordinary SSH hosts in the `ssh-host-outbound-tunnels` plan. Any account on the host can use the loopback listeners.
  The helm alone decides which services those ports reach, from its own settings for that connection.
- 2026-12-19 (R-D2FPQ, R-RXATZ, R-D7275, R-NQMYN): In the same plan the maintainer chose an immediate reconnect on a
  connected SSH host when its list changes and withdrawal on identity adoption. To close listeners even when the helm's
  machine goes silent, ordinary SSH supervisor connections with tunnels get the same two-minute deadline as environment
  connections.

- 2026-12-21 (R-XJC7V, R-Y8MF7) In `sandbox-create-flows`, the maintainer superseded the December 8 decision to leave
  the missing disclosure alone. Add and setup reruns must explain possible SSH key creation before the probe, even when
  the later confirmation is skipped. The operations that can generate a key stay the same.
- 2026-12-24 (R-07RYQ, R-7CNC8, R-FFS9P, R-MHSFN, R-YC4WY, R-C4JRZ): the maintainer decided that shown text spells out
  every character that draws as nothing, variation selectors included: "Reveal them except inside real emoji", under the
  rule "Always show it or say so" for approvals. The reason given: "If you're getting an approval card, the whole point
  of it is to certify that what you're looking at is what you are agreeing with." This narrows what the 2026-10-10
  confirmation of R-07RYQ was applied as: the code had left all variation selectors alone for the sake of emoji, an
  exception that stood only in a code comment. The planner read "inside real emoji" as one U+FE0F after a character
  Unicode lists with an emoji variation, a digit, `#` or `*` only as part of a keycap. U+FE0E is always spelled out, and
  so are the selectors that Japanese and Mongolian text uses for letter shapes. What is refused or removed did not
  change (R-99X1Y), so R-7CNC8 and R-MHSFN now name the narrower set and R-FFS9P says that the editor shows more escaped
  than a save refuses. R-C4JRZ now points at R-07RYQ for what locks a template's prompt in the launcher. R-YC4WY follows
  for the text box of an agent's form, which can only hold such a character raw: the answer is shown escaped above it as
  well; source: triage outcome `invisible-characters-unescaped-in-approvals.md`, planned in
  `approvals-show-hidden-text`.
- 2026-12-24 (R-R70J7): added `SessionType`, `StdinNull` and `ForkAfterAuthentication` to the settings that Farhelm
  overrides. They can cut its remote command off like the ones already listed, and every supported OpenSSH client knows
  them; source: triage outcome `openssh-floor-contradiction-blocks-overrides.md`, planned in `ssh-sign-in-completes`.

## Destructive consent

- 2026-12-26 (R-9BG71, R-M9NRD, R-JGQCF, R-JTD92, R-1P2ZG) In planning `durable-launch-records-and-force-delete`, the
  maintainer approved two warnings for one session's Delete in the app. The user can agree to stop whatever runs when
  Farhelm cannot verify it, including a failed run it cannot identify, or to skip unreadable launch records. This is an
  exception to the maintainer's word-for-word confirmation of 2026-12-13 that unreadable or corrupt launch records and
  unreadable recorded hosts refuse, and to the 2026-12-24 decision to keep refusing over a hung tab Farhelm could not
  reconnect to after its own restart. Both otherwise stand, as amended on 2026-12-25 for verified tabs the warning
  covered, for Replace, bulk Delete, an agent's Delete and an environment session's Delete, and for a first Delete
  before the warning is confirmed.
- 2026-12-26 (R-06A3M) In planning `durable-launch-records-and-force-delete`, the maintainer approved replacing the
  2026-12-24 advice for a damaged record, retained in the later Close decisions. Close can now point to a warned
  force-delete instead of saying that Delete will also refuse.

- 2026-10-01 (R-MSEN9, R-9BG71, R-SBZ3E, R-7KJS4): the maintainer confirmed that a destructive confirmation authorizes
  only what the prompt the user answered said would happen, including a prompt reworded while open, enforced by a
  precondition the supervisor checks, with a refusal changing nothing and a tab opened before the click accepted as
  closed with the others; source: P0221.1, P0221.2, P0221.3, P0221.4.
- 2026-10-26 (R-C8Q6V, R-2SRFP): the maintainer decided that GUI convenience state may lag behind a delayed helm reply
  or an agent or command-line change, and that only what a destructive action or a launch is shown and fenced against
  has to be current; source: P0666.1, P0666.2.
- 2026-11-14 (R-1PRZX): the maintainer decided that the desktop app follows the helm when Skip session confirmations is
  turned off, rather than restoring confirmations before the helm has saved the choice; source: P0528.9.
- 2026-12-08 (R-MSEN9, R-9BG71, R-T55JR, R-453WA): the maintainer decided that a terminal tab's Close is among the
  destructive confirmations whose answer covers only what was shown: the tab its question named, or with the question
  skipped the tab on screen; its question names the shell and everything it started rather than each program, and
  carries no liveness precondition; the close chord's unseen-tab gap (R-M0DN7) is the one code change; source:
  maintainer decision 2026-12-08
- 2026-12-13 (R-0CP42): the maintainer approved having the Skip session confirmations help name every Delete the switch
  never skips: a single session with open terminal tabs (R-PAD9D) and a sandbox or container session (R-KZ5JW). The help
  had named only the YOLO, host and trash exclusions; the environment Delete was never mentioned, and the open-tabs
  exception added a second gap; source: the maintainer's planning answers of 2026-12-13 for the
  `docs-and-comment-cleanup` plan (triage outcome `trailing-skip-confirmations-help-omits-open-tabs.md`).
- 2026-12-13 (R-9BG71, R-2PHC8): the maintainer approved scoping the same-run proof for a directly integrated agent's
  Error to rows whose agent the listing does not show as ended: once the supervisor reports that a failed agent ended,
  Stop, Delete and Replace follow the ordinary ended-agent consent, and a run guard sent before the agent ended still
  matches that run. Replace with's known gap now names an ended Error row restarted before create among the
  preconditions checked only at removal; source: the maintainer's Round 1 planning answers for the
  `acp-failed-session-uninstall` plan (TODO "Let a stopped, failed Antigravity (ACP) session stop blocking Uninstall.").
- 2026-12-13 (R-MSEN9, R-SBZ3E): aligned both rules with shipped behavior. R-MSEN9 now names hangup-ignoring survivors
  after an ended session (`CONTRACT/process-cleanup.md`, R-M5PQW) alongside R-A4QZ1 as an exception, since both terminal
  and direct-agent sessions read as ended while such a survivor runs and reap it on Stop or Delete. R-SBZ3E now notes
  that Restart settles stray earlier launches before its final consent check (`R-BB0YW`), so a late consent refusal
  leaves only what that settle did to earlier launches; source: maintainer review of the `agent-run-cleanup` plan,
  2026-12-13.
- 2026-12-13 (R-MSEN9, R-9BG71, R-YJHT6): the maintainer confirmed, word for word, that Delete and Replace (including
  Replace with, bulk actions and skipped confirmations) stop verified unreachable leftover agent runs automatically: an
  earlier or half-started run in a recorded host no runtime holds, which the user could neither see nor reach, is ended
  like a leftover background job (R-A4QZ1) instead of refusing the ended-agent or failed-run consent the displayed row
  carries, while foreign tags, unreadable or corrupt launch records, refused socket directories, unreadable recorded
  hosts and open tabs still refuse. Terminal and direct-agent hosts are treated alike. The same answers chose to end,
  too, a current run whose runtime was lost (a session whose agent terminal is gone while its agent still runs in a
  recorded host), which the user can no longer attach to; the 2026-12-14 landing added that case to the confirmed gloss
  so the text matches the approved behavior, and named the exception in the agent CLI's delete rule (R-YJHT6), which
  goes through the same Delete. Before, such a run refused that consent, which left a session whose displayed run had
  ended undeletable from the app unless a Restart could end the earlier run first; source: the maintainer's 2026-12-13
  planning answers for the `delete-leftover-agent-runs` plan (TODO "Let Delete stop leftover earlier agent runs instead
  of refusing or telling the user to Restart first.").

- 2026-12-20 (R-D49ES, R-5YFKT): the maintainer confirmed that import must disclose how many SSH host tunnels the
  inspected file carries, across how many hosts, and the access to local services that grants once connected. With none,
  importing clears existing SSH host tunnels and the question must say so. The separate export opt-in starts unchecked.
  Source: `ssh-host-outbound-tunnels`, decision 4.
- 2026-12-19 (R-X4PSX): the maintainer confirmed that plain bulk Stop skips session-owned billed environments and
  sessions whose host ownership or provider Farhelm can't verify. Skipped rows keep their marks and explain why, so
  stopping a group can't silently leave a session's own sandbox billing. Source: `disposable-billing-safe-stop`, Q4.
- 2026-12-20 (R-0QQ0X, R-N0VYH, R-CR7XB, R-HXPNJ, R-BTHWQ, R-MVW5B, R-G7ACS) The maintainer extended the 2026-12-19
  activity exception to fresh Running status on each eligible marked Stop target whose guard permits stopping a running
  agent. Quiet hosts with unmarked Idle sessions alone need no question. Skipping session confirmations skips only the
  tab trigger for Stop and suspend. Mixed selections and active or uncertain hosts still get one question listing the
  other sessions on every included host. The question can lose targets but never gain them. Resume never asks, even for
  mixed selections. Source: planning of `disposable-bulk-lifecycle`.
- 2026-12-20 (R-X4PSX, R-XDAA9, R-RY01J, R-3VDST, R-JNWNQ, R-BNK7N, R-D683N, R-KCWCF, R-KS7NC) The maintainer confirmed
  grouped environment actions on both marked surfaces, including Stop and suspend alongside plain Stop for Podman
  containers. Omit plain Stop for billed and retired rows alone, but keep it visible when a non-retired host is
  unresolved. Source: planning of `disposable-bulk-lifecycle`.
- 2026-12-22 (R-KS7NC): the maintainer decided that Stop and suspend leaves a host alone when one of its selected
  sessions drops out before the request, unmarking included. Before, a session unmarked during the activity check froze
  with the rest of the host; source: the maintainer's planning answers of 2026-12-22 for the `act-on-shown-frame` plan.
- 2026-12-20 (R-Q4DVY, R-87FAP, R-CCZG5) The maintainer confirmed that a busy marked sibling holds back the host. Once
  Stops start, continue after a failure but withhold Suspend and its recovery button there. Explain why on siblings
  without implying their Stops failed. Admitted failures clear marks like successes. Skipped rows stay marked. Source:
  planning of `disposable-bulk-lifecycle`.
- 2026-12-22 (R-2PHC8, R-MSEN9): the maintainer chose to freeze the failed run in Replace with's YOLO and hook-setup
  questions, so that a source that fails again while one is open is refused as it is by plain Replace's own question.
  Before, the question silently moved to the newer run under identical warning words. The same decision accepts that the
  open launcher keeps following the listing until it is submitted, the newer run included, and R-MSEN9 names that as an
  exception (R-4DGJ9); source: triage outcome `trailing-replace-with-silently-rebinds-failed-run.md`, question 4.
- 2026-12-22 (R-G7ACS, R-MSEN9): in the same answer the maintainer chose to keep rewording open bulk Stop, Delete, and
  Stop and suspend questions in place when a target's failed run changes, and to accept that Confirm re-arms for the
  newer run after one shown frame even when the error text is the same. The review finding had suggested keeping the run
  the question opened with, so that a newer one is refused, or showing the change. R-MSEN9 names the gap as an exception
  (R-4DGJ9); source: triage outcome `trailing-bulk-modal-silently-switches-failed-run.md`, question 4, which said "bulk
  modals"; the `bulk-modal-failed-run-spec` plan names the three.
- 2026-12-22 (R-9BG71): the maintainer chose that Delete and Replace of a session showing no shell tabs go ahead when
  its main terminal has stopped answering, a failed reconnect included: they end the process Farhelm originally
  connected to and leave whatever else answers there alone, also when Farhelm's record of starting the terminal is
  missing. This is an exception to the maintainer's word-for-word confirmation of 2026-12-13 that unreadable recorded
  hosts still refuse, which otherwise stands. Refusing when a different or unknown process answers there was rejected.
  Accepted gap: if what answers there now is a shell tab, its shell keeps running after the session is gone (R-NNGTQ);
  source: the maintainer's planning answers of 2026-12-22 for the `readoption-placeholder-adopted-process` plan.
- 2026-12-22 (R-PAD9D, R-CR7XB, R-0CP42, R-BTHWQ): the maintainer reversed the exception that let a bulk Delete of
  marked sessions follow Skip session confirmations when a session has open terminal tabs. Every Delete the user presses
  for such a session now asks, so that the policy does not depend on where Delete was pressed (R-KJ5VF); bulk Stop still
  closes tabs unasked with the switch on. This supersedes "a single session" in the 2026-12-13 R-0CP42 entry above; the
  rest of that entry stands. Source: the maintainer's planning answers of 2026-12-22, which confirmed the four rule
  texts word for word, for the `bulk-delete-open-tabs-confirm` plan.
- 2026-12-24 (R-9BG71, R-NNGTQ, R-FECXS, R-JTD92, R-1P2ZG, R-06A3M): the maintainer agreed with the council decision of
  2026-12-23 (`product-council/decisions/2026-12-23-delete-session-with-hung-tab.md`) that a confirmed Delete whose
  question covered the open tabs also ends a tab that stopped answering, without a second question. It still refuses
  when a tab was open but the question didn't mention it, when the agent runs again, or when Farhelm lost track of the
  tab's process. For that last case the maintainer chose to keep refusing over a hung tab that Farhelm could not
  reconnect to after its own restart, also for Replace, and approved the wording of the six rules. An agent's Delete
  carries the same guard and follows it. This is an exception to the maintainer's word-for-word confirmation of
  2026-12-13 that open tabs and unreadable recorded hosts refuse, which otherwise stands. Before, the user was refused
  over the very tab they had just agreed to close, and only a Restart first got rid of it; source: triage outcome
  `trailing-hung-shell-tab-blocks-close-and-delete.md` and the maintainer's planning answers of 2026-12-24 for the
  `deletes-finish-or-say-why` plan.
- 2026-12-24 (R-06A3M): the maintainer decided that a refused close of a tab whose record is damaged says so and names
  the record, and that the rule stops promising that Delete ends such a tab (the triage outcome
  `damaged-tab-close-advice-cannot-work`). Delete reads the same record and refuses as well (R-M9NRD). Close says of a
  tab whose process Farhelm knows only that Delete may end it, because a damaged record elsewhere in the session makes
  Delete refuse too. For a host that does not answer, or whose tag cannot be read, it names a Delete while the agent
  runs; the `deletes-finish-or-say-why` plan chose that for a host that does not answer. Source: triage and planning
  answers for the `tab-closes-ask-and-report` plan.
- 2026-12-24 (R-CR7XB, R-0CP42, R-3VXG8, R-9H18Q): the maintainer decided that Replace asks while the session has an
  open terminal tab even with Skip session confirmations on ("Replace asks when tabs are open, as Delete does"), from
  its menu, the top row and the recovery card. Before, the switch skipped every Replace question, and the card replaced
  a session on one click while it hid the session's running shell tab. The maintainer accepts such exceptions "as long
  as the circumstances under which we still require confirmation are sufficiently rare, justified, not unreasonable, and
  not annoying". Source: triage outcome `card-replace-ends-hidden-shell-tabs.md`, executed by plan
  `always-ask-before-hidden-loss`.
- 2026-12-24 (R-CR7XB, R-BTHWQ, R-MVW5B, R-G7ACS, R-4B1FS, R-HEN3Y, R-9H18Q): by the same decision, Restart/Replace of
  marked sessions asks once when it would replace a session with an open terminal tab, whether or not Skip session
  confirmations is on. Before, it asked nothing: with the switch on it closed the tabs on the click, and with it off it
  left those sessions out. The maintainer added the second half while planning: "Bulk Replace asks once, also with
  confirmations on. [...] Without this, people who want confirmations get less than people who turned them off." The
  question does not take over the gap accepted in R-G7ACS for bulk Stop, Delete, and Stop and suspend, where an open
  question follows a newer failed run whose words look the same: the maintainer accepted it for those questions only.
  Source: triage outcome `trailing-bulk-replace-skipped-confirm-closes-tabs.md`, executed by plan
  `always-ask-before-hidden-loss`.
- 2026-12-24 (R-X3S14, R-CR7XB, R-0CP42): by the same decision ("The next Cmd+W after a shown tab vanishes asks first"),
  the Mac's Cmd+W asks before deleting the session when it is the first input after the shown shell tab went and the
  main terminal took its place, even with Skip session confirmations on. Before, only the moment until the main terminal
  was on screen was guarded, which is shorter than a person can react, so a Cmd+W meant for a tab whose shell had just
  exited could end the session unasked. Source: triage outcome `cmd-w-after-tab-exit-deletes-session.md`, executed by
  plan `always-ask-before-hidden-loss`.
- 2026-12-24 (R-G7ACS): the maintainer decided that an action that is dropped always says so where the user acted, or in
  the notifications. A bulk action now reports in one window notice how many listed sessions were skipped because the
  list no longer showed them or could not be read. Updating the question's count as sessions leave was the accepted
  alternative; source: triage outcome `bulk-confirm-silently-skips-hidden-sessions.md`.
- 2026-12-24 (R-CR7XB, R-0CP42, R-BTHWQ, R-A2A3P): the maintainer decided that a question always shows everything the
  user agrees to, or says what it can't show. Delete of a session whose agent's host the supervisor refused for good now
  asks also with session confirmations skipped. Showing a status for it was the accepted alternative. This extends the
  2026-12-22 entry on R-PAD9D, R-CR7XB, R-0CP42 and R-BTHWQ, which otherwise stands; source: triage outcome
  `trailing-skipped-delete-of-refused-host-shows-no-status.md`. The plan's execution applied the same decision to a
  session whose later launch has a host the supervisor cannot read (R-6EKEX), a second lasting unknown that reached main
  after the maintainer approved the wording.
- 2026-12-24 (R-SBZ3E, R-MSEN9): both rules now say what the app already did. A Replace can also be refused before it
  creates anything, and the accepted failed-run gaps last as long as the question or launcher stays open, not one frame;
  source: triage outcome `trailing-consent-rules-misstate-replace-and-gaps.md`.
- 2026-12-24 (R-7KJS4): the maintainer gave the reason for the accepted gap; source: triage outcome
  `late-tab-closed-by-open-delete-question.md`.
- 2026-12-24 (R-WCVME, R-QT4W7, R-Y0FQK): the maintainer decided that an answer to Replace's YOLO question covers only
  the launch and host that the question showed, for the one-time and the permanent answer as well as the guarded one.
  The helm checks the launch again before it creates anything. If the host setting was saved and the window neither
  lists the session nor has it open, no message says so (accepted gap, decided on 2026-12-25). Sources: triage outcome
  `replace-yolo-answer-launches-changed-settings.md`, 'Fix all', and the question asked with plan
  `replies-match-session-changes`, 'Leave it unsaid'.
- 2026-12-25 (R-9BG71): the maintainer revised the 2026-12-24 ruling on a frozen shell tab after a supervisor restart.
  If the question covered the tabs, Delete and Replace can end one from its launch record and the verified process at
  its socket. Restarting the agent just to delete the session would use the same evidence. The maintainer confirmed the
  same rule for an ended agent and a matched failed run, including the refusals when the tab cannot be verified or a
  recorded agent host is unreadable. Sources include Q1 of
  `product-council/decisions/2026-12-25-deletes-finish-or-say-why-review.md` and the planning answers for
  `close-and-delete-frozen-shell-tabs`.
- 2026-12-26 (R-1TMAS, R-BV9CM, R-06A3M): the maintainer chose to let Close end a verified frozen tab even after a
  supervisor restart, so the user can keep a working agent. A close's retry still ends with the supervisor, but a listed
  tab can be closed again or ended by Stop. This partly supersedes the 2026-12-24 decision on Close's advice. Close ends
  tabs for which it used to suggest deleting the session while the agent runs, and the change to Delete above had
  already removed that condition from the advice for those tabs. The damaged-record refusal stands. See the planning
  answers for `close-and-delete-frozen-shell-tabs`.

- 2026-12-26 (R-CR7XB, R-0CP42, R-BTHWQ, R-9H18Q, R-3VXG8, R-A2A3P, R-4B1FS, R-HEN3Y, R-4MQ7F): Replace of a session
  whose status Farhelm has lost for good now asks even with session confirmations skipped, alone or as part of
  Restart/Replace of marked sessions. Previously only Delete asked on that account. Restart still doesn't ask. With
  confirmations on, the plan kept such a Replace out of the batch. For a directly integrated agent whose later launch
  has an unreadable host, the supervisor would refuse the bulk Replace even after confirmation (R-M429Y). This extends
  the 2026-12-24 decision on R-CR7XB, R-0CP42, R-BTHWQ and R-A2A3P, which otherwise stands. Sources were TODO “Make
  Replace ask on permanently lost status even with confirmations skipped, and name sandboxes/containers in bulk Delete”
  and the maintainer's approval of plan `bulk-action-prompts-and-marks` and its rule texts.

- 2026-12-26 (R-PAD9D, R-BTHWQ, R-5JTFV): The maintainer chose to ask once before deleting interrupted sessions, even
  without a Resume offer. The user can lose the way back into a conversation in Farhelm even though capture only reads
  the agent's records. Source: `interrupted-sessions-deleted-without-question.md` in #6855.

- 2026-12-26 (R-SBZ3E, R-CR7XB, R-0CP42, R-4PAGG, R-YNKQ8) At planning for `durable-launch-records-and-force-delete` the
  maintainer approved one follow-up question after a refused single-session Delete. The first press did not cover
  stopping whatever still runs or, with an unreadable launch record, leaving an untracked shell running. Both warnings
  therefore start on Cancel, even when the original question would start on Delete. Skip session confirmations never
  skips either warning and its help says so.

## Keyboard focus rulebook

- 2026-12-29 (R-V7ZBZ) On Linux a click on a text size button took focus and the next space changed the size again. Plan
  `shared-control-feedback` kept the keyboard where it was for these buttons and the bottom bar's copy fields. Forcing
  focus back to the terminal would have taken it from someone using Tab to reach the controls (R-QTNR6).

- 2026-12-26 (R-S0XCJ, R-K0SBY, R-D1FSJ) The maintainer chose to keep an expired SSH question open until dismissal. The
  two-minute limit still ends the attempt. Letting focus go home then could send the rest of a password to a terminal,
  outside the gap the maintainer accepts for ordinary typing. See triage outcome
  `sign-in-question-vanishes-unannounced.md`, plan `expired-signin`.
- 2026-12-26 (R-REG31, R-Y35VV, R-S0XCJ): the menu guard in plan `menu-escape-focus-and-waiting-forms` (TODO `pf-019`)
  narrows both “Enter after a close goes to whatever has focus” (2026-11-10) and “a new press still counts at once”
  (2026-12-24). An Enter or Escape aimed at a menu that just vanished could submit to or interrupt the agent.
- 2026-12-26 (R-2805S, R-KR9GC, R-V4P1S, R-PZA4M): tracing those closes for plan `menu-escape-focus-and-waiting-forms`
  (TODO `pf-019`) turned up an omission. The marked-session menu already closed when its offered actions changed. Naming
  it here changes nothing about when it closes.

- 2026-11-10 (R-S0XCJ, R-1AA63, R-2805S, R-RBT5F, R-8E0C9, R-6V6DF, R-V4P1S, R-JEQ5E, R-DJG9G, R-P7CB7, R-GF2M4,
  R-54J4H, R-Y35VV, R-2A0B1, R-AMC9A, R-1V053, R-QTNR6, R-R9CNH, R-7MQW1, R-KE5VJ, R-RVVD7, R-CAC7H, R-YNKQ8, R-4PAGG,
  R-VHSJ2, R-9K1CK, R-REG31, R-RPNXY, R-M8STH, R-FSJA7, R-1Q5TH, R-QSX65, R-CQBAQ, R-K8WN2, R-JM7S7, R-DK175, R-KR9GC,
  R-ZQ9X6, R-WNTDZ, R-9GM3R, R-N1BTB, R-G9FHQ, R-8Y6EZ, R-714H9, R-ZGVYP, R-ER4E9, R-SDZ3R, R-W4PPP, R-A06TZ, R-HHRNV,
  R-R6TZG, R-R42A3): the maintainer confirmed the whole keyboard focus rulebook after a walk through thirty concrete
  scenarios; the rulebook took precedence over older focus wording elsewhere in the old product spec (R-ZQNZD); source:
  P0378-P0409 dated stamps, P0375.1, P0376.1, P0376.2.
- 2026-11-10 (R-ZQNZD): before that confirmation, focus had been decided one bug at a time, mostly in code that ran when
  something finished later (async completion paths), and each fix answered only the case in front of it; source: P0377.1
- 2026-11-10 (R-V4P1S, R-DJG9G, R-QTNR6, R-S0XCJ, R-GF2M4, R-Y35VV): walkthrough cases that settled disputed points came
  out of that walk and were kept as acceptance cases because each one had gone wrong before; they are now folded into
  the rules they test; source: P0402.1, P0403.1-P0409.1.

retired: R-29880

retired: R-XCPP2

retired: R-NGQYG

retired: R-DKMNM

retired: R-6H2SJ

retired: R-5743Y

retired: R-976QA

- 2026-11-21 (R-V4P1S): decided the exception that a Replace whose source is still the selected session selects its
  replacement when it finishes, even after the user moved on; source: P0380.1.
- 2026-10-17 (R-2J825): the maintainer accepted races between two input means within tens of milliseconds, with the firm
  bound that a race never runs a command or destructive action the user did not activate on a visibly focused control;
  source: P0399.1, P0399.2.
- undated (R-W4PPP): the keyboard-reach rule read "in every engine Farhelm ships on, WebKit included", from the webview
  app on WebKit; the GPUI desktop app links no WebKit, so the rule names the platforms it ships on (macOS and Linux);
  source: P0400.1.
- undated (R-K8WN2): the list of dialogs without the empty-space click rule names "the host update confirmation",
  although host Update starts without a confirmation; the entry is kept as stated and names no dialog today; Rename, tab
  close and the interrupted card's Replace question were checked and still lack the rule; source: P0391.2.
- 2026-12-08 (R-8E0C9): the maintainer decided that the moved-on test also governs a refused answer's move of focus to
  Cancel: any key press or click inside Farhelm since the answer was pressed counts, including presses on the question's
  backdrop or empty space, an Escape or Close the busy question held, and macOS clicks that focus nothing, and the
  refusal then does not move focus to Cancel; this settles the open question between P0379.1 and I0138.4, I0138.5, and
  replaces the 2026-11-16 direction; the code still moves focus to Cancel while focus stayed on the answer pressed;
  source: maintainer decision 2026-12-08
- 2026-12-08 (R-2805S): the maintainer decided that an anchored question closes when its anchor goes, even while its
  subject remains (a tab close question under the all-tabs button closes when that button hides), settling the open
  question between P0394.1 and I0138.11; source: maintainer decision 2026-12-08
- 2026-12-08 (R-2805S): decided that a reset of the connection to the helm closes every dialog and question, a centered
  question waiting on its answer's request included, settling the open question between P0394.1 and I0138.12; source:
  resolved on the maintainer's behalf 2026-12-08, at their request, as a question needing no product judgment
- 2026-12-08 (R-DK175, R-JAXZF, R-Z7T07, R-Y8HCE, R-B54V2, R-Q3A03, R-J7ZH8, R-B3WX3, R-TB8SP, R-CVYYR, R-6Z885,
  R-R42A3): decided that closing something the user opened returns focus to where it was before it opened, even when the
  button that opened it never held focus, settling the open question between P0392.1 and I0094.10; R-JAXZF and the other
  surface rules listed, which returned focus to the control that opened their dialog, menu or list, defer to R-DK175 and
  share its gap, which R-R42A3 lists; the code still returns focus to the opening button on macOS; source: resolved on
  the maintainer's behalf 2026-12-08, at their request, as a question needing no product judgment
- 2026-12-08 (R-R9CNH): decided that with no terminal on screen and an empty fleet focus rests on Welcome's Start a
  session, settling the open question between P0385.1 and I0095.3; source: resolved on the maintainer's behalf
  2026-12-08, at their request, as a question needing no product judgment
- 2026-12-08 (R-Y35VV, R-RSZ8T, R-QZBPF, R-NJ651, R-REG31): reconciling the key-ownership rules, which assumed every
  session's main surface is a raw PTY terminal, with the direct-agent surface: the surface stands where the agent
  terminal would as the session's home for global and session shortcuts and R-REG31's Escape guard, while its prompt
  editor is a text field for Emacs keys, the Linux Delete chord and the sequence prefix; its permission request answers
  to the surface's own key listener only, never to keymap bindings (the GUI's R-AMSNJ); source: maintainer decision
  2026-12-08, on the planning questions page of the `directly-integrated-harnesses-acp` plan
- 2026-12-09 (R-Y35VV, R-DKAHM): narrowed the direct-agent wording of R-Y35VV to what approval 18 says: a waiting item
  takes none of the prompt editor's keys, while Tab moves focus from the editor as in any text field, so the editor does
  not keep Tab; and named the prompt editor's input-method composition in R-DKAHM's IME case, which the tab chords
  already respected; source: maintainer decision 2026-12-08, approval 18 on the planning questions page of the
  `directly-integrated-harnesses-acp` plan
- 2026-12-10 (R-Y35VV): said in R-Y35VV's summary that the surface's own ask bar keys are R-N40W8's, so the rule carries
  what approval 18 made the surface; source: maintainer decision 2026-12-08, approval 18 on the planning questions page
  of the `directly-integrated-harnesses-acp` plan
- 2026-12-10 (R-S0XCJ): decided that in a directly integrated agent's session focus goes home to the agent's surface in
  place of the terminal, said in R-S0XCJ's detail and pointed to from its summary, so that a reader of the summary alone
  does not send focus to a shell tab; the other focus rules that say "the terminal" follow R-S0XCJ (R-ZQNZD) and need no
  wording of their own; source: answered on the maintainer's behalf 2026-12-10 by the plans landing monitor, on a block
  of the `directly-integrated-harnesses-acp` plan
- 2026-12-11 (R-Y35VV): named the direct-agent surface's open slash-command menu beside its ask bar as the surface's own
  keys, and said in the detail that plain Tab completes the menu's highlighted choice while the menu is open instead of
  moving focus; Shift+Tab still moves focus, so the transcript stays reachable; source: maintainer approval at planning
  of the `acp-slash-commands` plan
- 2026-12-13 (R-YNKQ8, R-4PAGG): the maintainer approved recording that deleting a disposable sandbox or container host
  starts on Cancel: R-4PAGG now covers confirmations that irreversibly delete such a host, and R-YNKQ8 lists only
  ordinary host removal among the confirmations that start on their confirming button. The app already started those
  deletions on Cancel, and its comments credited R-4PAGG with "A risky action that cannot be undone starts on Cancel", a
  sentence the old product spec had dropped in #4216, so the rules as written contradicted the code; source: the
  maintainer's planning answers of 2026-12-13 for the `docs-and-comment-cleanup` plan (triage outcome
  `trailing-citation-rewrite-misattributions.md`).
- 2026-12-13 (R-ZQ9X6, R-0R196, R-MRDFC, R-SH3DN): the maintainer approved narrowing "focus follows the thing" for
  menus. A menu opened from a row's ⋯ button or with Shift+F10 moves with its row, while a context menu opened at the
  pointer by a right press stays at its opening coordinates while the list shifts and closes if its row disappears, the
  usual desktop behavior the code had already chosen on purpose; source: the maintainer's planning answers of 2026-12-13
  for the `terminal-tabs-menus-and-streams` plan (triage outcome `trailing-pointer-menu-does-not-follow-row.md`).
- 2026-12-13 (R-DK175, R-M8STH, R-RDWSH, R-W310D, R-RGF7Y, R-HHT6W): the maintainer approved naming R-DK175's two
  exceptions in the rules themselves: Escape on a session-header question returns focus to the terminal even when the
  header button held focus, while its Cancel follows R-DK175, and Keep editing or Escape on the Templates editor's
  unsaved-changes question returns focus to where it was inside the editor, or to the Name field when focus was outside
  it; and rewording the welcome pane's Add a remote host and Send feedback links and the row menu's pin moves, which
  still said focus came back to the link or the menu button, to defer to R-DK175. The Templates question had always
  returned to Name; returning inside the editor is new with this decision. source: the maintainer's planning answers of
  2026-12-13 for the `settings-dialogs-and-focus` plan (triage outcome `trailing-focus-return-change-loose-ends.md`).
- 2026-12-14 (R-W310D, R-1AB5B): R-W310D's detail now says a press that focused no control, as a macOS click, is judged
  by where focus was as the press began. Read literally, its earlier wording sent a macOS click on Close from Model to
  the Name field, against the approved R-1AB5B, which names a macOS click from Model as staying in the editor, and
  against the code; behavior is unchanged; source: spec-compliance review at the landing of the
  `settings-dialogs-and-focus` plan.
- 2026-12-13 (R-K8WN2): the maintainer approved, word for word, adding the tunnel consent warning to the dialogs whose
  empty space keeps focus on the control in use. The warning's Allow became fallible: it keeps the warning up until the
  consent save is stored and shows a refusal inside it, and a fallible centered answer needs the rule (R-X70QV); source:
  the maintainer's triage decision of 2026-12-12 (outcome `trailing-tunnel-consent-save.md`), with the rule wording
  approved in the `tunnels-and-transcript-links` plan's planning answers of 2026-12-13.
- 2026-12-14 (R-4PAGG, R-YNKQ8): reconciled with the confirmed configuration import (R-D49ES): its question, which
  irreversibly replaces the active configuration, starts on Cancel like the deletion of a disposable host, and R-YNKQ8's
  cross-reference names it; source: the `config-export-import` plan's spec compliance list
- 2026-12-14 (R-2805S): reconciled with the confirmed configuration import (R-D49ES, R-5YFKT): an import that may have
  replaced the configuration resets Settings' custom agent and recipe forms and takes their unanswered footer Delete
  confirmations away with them, a second Settings exception beside a Save chosen in an unsaved-changes question, since
  the import is the user's newer answer and replaces what that confirmation is about; a leftover list's Delete question,
  about something the import leaves alone, refuses the import instead (R-818J3); decided at landing, not confirmed by
  the maintainer; source: the `config-export-import` plan's landing spec-compliance review
- 2026-12-13 (R-9GM3R): the maintainer approved, verbatim, narrowing the one-highlight rule to dropdown and context
  menus, with "field-driven suggestion lists (such as the launcher and quick switcher)" and a directly integrated
  agent's slash-command menu keeping Enter on the keyboard highlight while pointer hover only shades a row for clicking,
  so a resting pointer cannot redirect Enter; those lists already behaved that way, and the rule's earlier wording had
  read as covering them; source: the triage decision of 2026-12-12 on the slash menu's hover target, with the wording
  approved in the `direct-agent-slash-menu-origin` plan's planning answers of 2026-12-13. The summary then put
  "field-driven suggestion lists" as lists whose field or picker button keeps focus, naming the launcher's folder
  dropdown and Host picker, so that "dropdown" could not be read as taking in those two launcher lists. R-EC8PY already
  groups their rows with the field-driven ones, and they are launcher lists in the approved detail's sense; the
  guarantee is unchanged
- 2026-12-15 (R-DKAHM, R-M0DN7): narrowed R-DKAHM's IME case to marked text in the focused direct-agent prompt editor,
  as for a terminal: marked text an input method left in an editor that lost focus, or that an inert or closed surface
  no longer draws, is no composition and no longer holds the tab chords back. This refines, and does not reverse, the
  2026-12-09 naming of the editor's composition under approval 18; R-M0DN7's list of states where the new-tab and close
  chords do nothing names the focused editor beside the focused terminal to match the code, an alignment not separately
  confirmed by the maintainer; source: maintainer decision on the 2026-12-12 triage page (submission 1), review finding
  `trailing-direct-agent-ime-and-escape-focus-bugs.md`, executed by plan direct-agent-surface-and-composer, PR 4.
- 2026-12-23 (R-DKAHM, R-M0DN7): the IME case now also covers the text field of a form a direct agent asks the user to
  fill in, since that field stands where the prompt editor was. The 2026-12-15 condition is unchanged: only marked text
  in a focused, drawn field counts; source: the `direct-agent-antigravity-questions` plan.
- 2026-12-24 (R-M0DN7): the maintainer approved naming each state in which New terminal, and so its chord, is refused: a
  request on the session, a change to its environment, or an open lifecycle question (R-DEXZZ). The rule had named only
  a pending request. The question about starting a Replace in YOLO mode is drawn in place and does not hold the
  keyboard, so a tab opened beside it could take the session from the Replace being confirmed. Source: triage outcome
  `new-terminal-during-yolo-question-drops-replace` and planning answers for the `tab-closes-ask-and-report` plan.

- 2026-12-20 (R-Y35VV, R-REG31, R-B6QNX, R-DBDAA, R-X7RG1): the maintainer confirmed the voice exception to R-Y35VV
  during planning for `voice-dictated-prompts` (R-SMCM7). The shortcut and active dictation's Escape precede terminal or
  editor input. Escape cancellation arms the same half-second guard as closing the last menu. Ordinary typing stays live
  in toggle mode. Reconciled the guard, layer order and editor rules under R-4DGJ9.
- 2026-12-24 (R-6V6DF): the maintainer decided that the second click of a double-click never answers a question
  (R-45WFZ), which narrows the ordinary input after a dismissal that they had confirmed on 2026-11-10; source: triage
  outcomes `double-click-launch-answers-its-warning.md` and `double-click-delete-session-deletes-sandbox.md`, executed
  by the `questions-need-a-fresh-click` plan. The same decision stops such a click from closing a further tab (R-Z8SP5);
  source: triage outcome `second-close-click-ends-next-tab.md`.
- 2026-12-24 (R-6V6DF, R-GJ3JZ): the later clicks of a double-click on the file status line at the top of a terminal or
  transcript, or on a refused click's explanation in its place, reach nothing under it, although the first click already
  put it away. This applies the maintainer's decision to ignore stray input, and is one more exception to a fresh press
  after a dismissal counting as ordinary input. Without it the second click acted on the text that the message had
  covered. Source: triage outcome `top-message-click-acts-underneath.md`, executed by plan `terminal-links-open-whole`.
- 2026-12-29 (R-6V6DF, R-EF4P7): Dismiss on a dictation message absorbs later clicks in the same sequence. Otherwise a
  second click can act on text the message covered. Source: plan `dictation-pill-feedback`.
- 2026-12-28 (R-6V6DF, R-EDBS2): the plan extended the same protection to Dismiss on upload messages in terminals and
  chats. The second click could select text and replace the clipboard after the strip disappeared. The next independent
  click still works immediately. Source: plan `absorb-upload-dismiss-clicks`.
- 2026-12-29 (R-6V6DF, R-FYHV7) Plan `session-errors-and-retry` extends the same protection to Dismiss on a session's
  outcome line. Another row or a Restart button can move under the pointer between clicks.
- 2026-12-24 (R-R42A3): the gap in what an approval card tells a screen reader shrank. Values that wrap, the text inside
  the command, wrapper and message boxes, and the reason an answer was refused are now read out, because each is drawn
  as a host sentence, which has an accessible name. That came with the fix for right-to-left text (R-V21EK). The rest of
  the gap stays on the list; source: triage outcome `approval-hides-right-to-left-prompt.md`, planned in
  `approvals-show-hidden-text`.
- 2026-12-24 (R-2805S): the maintainer decided that a session's open sidebar menu closes when its items change. Until
  then the rule kept it open through any update, so an agent that ended by itself could put Delete under a click meant
  for Stop. This narrows the 2026-11-10 confirmation of the rulebook for this menu alone. Source: triage outcome
  `row-menu-shift-puts-delete-under-stop-click.md`, executed by plan `menus-act-on-what-you-chose`.
- 2026-12-24 (R-KR9GC, R-PZA4M, R-V4P1S): a finished launch no longer leaves an open session menu as it was, because the
  menu's waiting reasons go when the launch ends, and any late result that changes such a menu's items closes it and
  returns focus. For the same reason, focus on an item that goes leaves with the menu instead of moving to the item that
  takes its place. The maintainer was not asked about these: they follow from R-2805S and R-DK175. Source: the same
  plan.
- 2026-12-24 (R-2805S): the maintainer decided that a group's open sidebar menu closes too, where the group below going
  could put Ungroup, which asks nothing, under a click meant for Move down; source: triage outcome
  `group-menu-shift-puts-ungroup-under-move-down.md`, executed by plan `menus-act-on-what-you-chose`. This narrows the
  2026-11-10 confirmation for group menus too, and R-KR9GC, R-PZA4M and R-V4P1S follow it as they do for session menus.
- 2026-12-24 (R-2805S): the maintainer took the council's opinion on the stray-input findings, which extends the
  exception for a sidebar menu whose items change to a host's menu; source: the triage outcome for
  `host-menu-items-move-under-click`. R-KR9GC, R-PZA4M and R-V4P1S name host menus too, because they follow from it.
- 2026-12-28 (R-2805S): the maintainer decided that a press on the marked-session menu chooses nothing once its actions
  have changed, or too few marks remain, and it is closing. Until then the menu drew its new items for one frame, and at
  the bottom of the window Delete could move under a click meant for Pin. Source: triage outcome
  `trailing-marked-menu-shift-before-close.md`, plan `ignore-stray-clicks`.
- 2026-12-24 (R-G2CDR): the maintainer decided that a waiting launch form comes back only for the same action on the
  same session, and that a form for one session is kept when "Replace with…" opens on another. This replaces the
  2026-12-08 decision, in which New and Clone brought back whatever waited. The app did so for "Replace with…" as well,
  so choosing it on one session could open another session's form and replace that session. Source: triage outcome
  `replace-with-opens-other-sessions-launch.md`, executed by plan `menus-act-on-what-you-chose`.
- 2026-12-24 (R-613A0): asked "Should everything work with only the keyboard, and be read out by a screen reader?", the
  maintainer answered "Fix them all". One of the findings that settled: choosing another waiting approval request from
  the keyboard sent focus home to the terminal, so the next Tab or Enter went to the agent. Focus goes to Copy ID and
  not to an answer, where a second Enter would answer, nor to a new focus stop on the card itself; source: the triage
  outcome `choosing-waiting-request-sends-focus-to-terminal.md` and the `approval-cards-tell-everything` plan.
- 2026-12-24 (R-AMCX3, R-R6TZG): the same answer settled that a notice across the top of the window is read out when it
  appears. Until then a screen reader found some notices only if the user went to them, and others, such as a lost
  connection or a session that didn't start, not at all. The rule is about the words alone, because a live setting on
  the whole notice area would also read out every Dismiss button. R-R6TZG had called a status role an announcement,
  which it never was, so its description of a test now says what the test checks; its promise did not change. Source:
  the triage outcome `trailing-voice-notice-banner-static-label.md` and the `screen-readers-hear-changes` plan.
- 2026-12-25 (R-8E0C9, R-REG31, R-R42A3): typing through an input method now counts as moving on, as the maintainer
  decided on 2026-12-24 under "Your last choice wins": a launch that finished while someone wrote Japanese to another
  agent used to switch sessions in the middle of the sentence. R-8E0C9 keeps its wording, since it already said any key
  press. Linux reports an input method's text and not its keys, so R-R42A3 lists what it can't tell apart, the early end
  of R-REG31's guard among it, as a known gap and not as accepted; source: triage outcome
  `input-method-typing-not-counted-as-moving-on.md`, plan `keyboards-type-their-letters`.
- 2026-12-24 (R-DK175, R-JV4T2): the maintainer approved naming a third exception in R-DK175: closing Rename opened by
  its shortcut returns focus to the terminal even when another control held it. R-JV4T2 already said so and the app does
  it on purpose, but the list approved on 2026-12-13 left it out, so someone following R-DK175 could have sent the
  user's typing elsewhere. Source: triage outcome `trailing-r-dk175-omits-r-jv4t2-exception.md`, plan
  `rules-terminal-and-agents`.
- 2026-12-24 (R-R6TZG): widened from text to controls. Asked "Should everything work with only the keyboard, and be read
  out by a screen reader?", the maintainer answered "Fix them all", which included telling screen readers which controls
  are unavailable, everywhere, and they approved that on Linux the word goes into the name of the controls whose state
  the accessibility system is not told. This widens the 2026-11-10 confirmation; source: the triage outcome
  `unavailable-controls-read-as-available.md` and the `screen-readers-reach-controls` plan.
- 2026-12-24 (R-R42A3, R-W4PPP): the session bell's list left the known gaps, because its entries and the sidebar
  panel's are now a scroll stop of their own; source: the triage outcome
  `notifications-panel-not-keyboard-scrollable.md`.
- 2026-12-26 (R-54J4H, R-Y35VV, R-1W0T8): the maintainer chose Shift+Cmd+A on a Mac and Ctrl+Shift+A on Linux to focus
  Copy ID on the open approval card. A stray Enter there approves nothing. They knew about the Mac Services shortcut on
  the same chord and the cost of reserving both chords for Farhelm. A stored dictation shortcut on either chord falls
  back to Right Option, and a configuration containing one as its dictation shortcut is refused on import. Source: plan
  `approval-card-focus-and-shortcut`.
- 2026-12-26 (R-613A0, R-GF2M4, R-1AA63, R-S0XCJ, R-EN4P4): the maintainer chose to keep the keyboard on the next
  waiting approval card even over an open dialog or menu. Escape goes back, as does running out of cards. A focused card
  going away is now an exception to the rule confirmed on 2026-11-10 that when focus is lost on the page it goes home to
  the terminal. Otherwise the next Tab or Enter meant for a card could reach the program. Source: plan
  `approval-card-focus-and-shortcut`.
- 2026-12-28 (R-59R82, R-019J8, R-Y35VV, R-1W0T8, R-AM5N4) The maintainer chose Command+B on Mac and Ctrl+Shift+B on
  Linux to move focus between Sessions and the session home, and Command+comma for Mac Settings. They accepted losing
  Ctrl+Shift+B in Linux programs and reserving all three chords for Farhelm. A stored dictation shortcut on one falls
  back to Right Option. A configuration using one for dictation is refused on import. See the keyboard decision in plan
  `session-list-keys`.

- 2026-12-26 (R-G2CDR, R-JEQ5E): two waiting forms can have the same agent and folder. The shared notice names the
  newest form's session and counts the others, so the user knows which form Open launcher will bring back. Source: the
  TODO to name the original session, plan `menu-escape-focus-and-waiting-forms`.
- 2026-12-26 (R-Q8HQG): the same notice offered a question and a failed launch and called both a failure. It now
  distinguishes them, and leaves open whether a restart whose reply was lost succeeded. Source: the TODO to name the
  original session, plan `menu-escape-focus-and-waiting-forms`.

- 2026-12-27 (R-DK175, R-EN4P4) The maintainer confirmed that closing a dialog or warning opened from an approval card
  over a confirmation or menu must skip destructive controls. Clicking Tunnel and open could leave Delete as the control
  to return to. A second Enter after Cancel or as Allow finished saving could then delete the session just as easily as
  one arriving when the request expired. The user now has to select Delete again. See item 95, the first question in
  `product-council/decisions/2026-12-26-approval-card-focus-and-shortcut-review.md`, and plan
  `card-dialog-safe-focus-return`.

## Input that arrives before the screen catches up

- 2026-10-10 (R-5NHH8, R-G9KB0, R-MJERP, R-YT23K): the maintainer confirmed that early input in the sub-second window
  before a redraw, or in a hidden dialog, may be carried out as delivered; that by default an action uses the frame the
  user was shown and is ignored when that frame is unshown or its target out of view; that a Cancel and submit arriving
  together may still submit; and that guards the spec names explicitly still hold; source: P0665.1, P0665.2, P0665.3,
  P0665.4, I0130.1
- 2026-11-21 (R-NX2GG, R-XRNS6): the maintainer decided that a control still shown after its target changed may be used
  when the helm refuses what is no longer valid or the result is trivially undone, and that a key or click may act
  before a frame shows a background update, except for destructive confirmations and session-retiring launches; source:
  P0667.1, P0667.2
- 2026-11-26 (R-P2EH0, R-QH32R): the maintainer decided, as an exception to the 2026-10-10 out-of-view rule (R-G9KB0),
  that Enter acts on an arrow-key highlight even when it has scrolled out of view, with scrolling changing nothing else;
  source: P0668.1, P0668.2
- 2026-12-21 (R-P2EH0, R-N40W8, R-7Q1B1): the maintainer narrowed the 2026-11-26 exception in the
  `antigravity-acp-turn-transcript` plan. A direct agent's permission option must be shown in full before it can answer,
  even if the user chose it with the arrows. A key aimed at a hidden answer reveals it first.
- 2026-12-08 (R-M0DN7): decided that the shell tab close chord ignores a press aimed at a tab drawn but not yet on
  screen, or gone, even while its close button is enabled, settling the open question between P0239.4 and I0129.2,
  I0129.3; the code still closes the tab set's current tab (queue item
  trailing-close-tab-shortcut-acts-on-unshown-tab.md); source: resolved on the maintainer's behalf 2026-12-08, at their
  request, as a question needing no product judgment
- 2026-12-13 (R-5W6NH, R-4YZ96): the maintainer approved spelling out that on Wayland, Enter pressed while a text-field
  paste is still being fetched may submit the form with the prior text, and that the late paste is then dropped once the
  field is read-only or closed, as part of the key-ordering tradeoff already accepted to keep the window responsive
  while a slow clipboard owner answers; source: the maintainer's planning answers of 2026-12-13 for the
  `settings-dialogs-and-focus` plan (triage outcome `trailing-wayland-submit-overtakes-field-paste.md`).
- 2026-12-15 (R-5W6NH): decided that on Wayland, when the user pastes another program's text into a text field and
  pastes again before the first text arrives, only one of the two lands and it may be the earlier one, with the
  clipboard as it stood then, as every text field already behaved and the direct-agent prompt box did before it read the
  clipboard for files and images first; the rule no longer promises that a second paste always drops the first, and the
  prompt box's paste was not changed for it (inserting pasted text in its own code instead of the text input library's
  paste would put the whole text at every cursor rather than one line at each); source: the landing monitor's answer of
  2026-12-15 on the maintainer's behalf, under the maintainer's standing instruction of 2026-10-28, to the block of the
  `direct-agent-surface-and-composer` plan (PR #5647).
- 2026-12-24 (R-5W6NH): the maintainer decided that a form's growing text box takes pasted Windows line endings as plain
  line breaks. Kit keeps the carriage returns, and one of them locked a first message until it was cleared. The planner
  limited the change to what is pasted, because R-GG4C8 keeps a stored post-clone command as stored; source: triage
  outcome `pasted-line-endings-lock-prompt.md`, planned in `direct-composer-keys`.
- 2026-12-24 (R-5W6NH): the maintainer decided that text whose paste finishes after a directly integrated agent's
  session has closed stays out of the draft, and that Farhelm says it was not added. It used to go into the hidden draft
  unannounced. Keeping the text anywhere but on the clipboard was not wanted. The plan gives up an earlier paste's note
  once the user pastes again; source: triage outcome `trailing-direct-agent-async-text-paste-closed.md`, planned in
  `direct-composer-keys`.
- 2026-12-22 (R-XRNS6): the maintainer decided that Restart with, like Replace with, ignores a press aimed at an action
  the user has not been shown; source: `lore/2026-12-22-structural-improvement-assessment.md`, "Maintainer decisions,
  2026-12-22"
- 2026-12-24 (R-G9KB0): the maintainer decided "Ignore stray input everywhere" and, for a screen reader's press, to
  "Press only if the chosen control is really on top", in the vendored GPUI. Until then the press went to whatever was
  drawn at the middle of the chosen control. Scrolling the control into view first was left out as a new behavior;
  source: triage outcome `screen-reader-press-hits-control-on-top.md` and the `card-presses-hit-their-target` plan

## Helm and topology

- 2026-11-12 (R-01SVB, R-CVX6K, R-SDEVM): when the GUI moved to a native app on macOS and Linux, the maintainer decided
  that Farhelm serves no browser UI ("a large part of the point is to drop the entire browser mess") and that a remote
  helm is not offered now, while keeping the helm concept ("we DO still want to keep the 'helm' concept ... we may still
  support running a remote helm"). The standalone helm, started without the app by `farhelm helm run` or through the
  systemd units `farhelm helm setup` wrote on a Linux machine, served no UI and was removed together with both commands;
  decided on 2026-11-13 and confirmed on 2026-11-16; source: P0015.1-P0015.4
- undated (R-6G602): an earlier `farhelm helm setup` command wrote systemd user units for a helm on Linux machines; that
  command was removed. Units it left behind still exist on some machines, which is why the uninstall rule names them;
  source: P0105.3
- undated (R-8FMG8): earlier releases had a `farhelm helm setup` command that wrote the supervisor unit, marking it
  `# managed-by: farhelm helm setup`; that command was removed, and provisioning treats such units like its own; source:
  P0685.3

## Losing the connection to the helm

- 2026-11-12 (R-E2H8W, R-PT9X1, R-RPC8S, R-J5DDH, R-SWM7Z, R-2N7QS, R-YDC47, R-TQH4R, R-F15FJ, R-KD04V, R-8BYNK,
  R-ZN7G5, R-K4T2F, R-97RYH, R-EYM56, R-HTCR3): the maintainer decided that the window and its helm behave as if joined
  by an infallible, ordered stream, in their words: "We need an abstraction that works as if there's an infallible,
  ordered stream between the UI and the Helm. If that is actually failing, that needs some kind of UI reset ... so that
  we don't spread complexity all over the place."; and that any break resets the whole window the same way: inert while
  reconnecting to the same helm, rebuilt from the helm's report, one generic notice, the selection and chosen terminals
  kept, everything else started over, duplicates around a reset accepted, a refused credential ending on Retry, and the
  app exiting only when its helm has ended. The paragraph that follows the decision in the text, undated, adds that a
  started action is still never lost silently (the generic notice reports it when the connection breaks first) and that
  terminal streams and file transfers travel on their own connections, so their failures alone do not reset the window;
  source: P0648.1, P0648.2, P0649.1, P0650.1, P0651.1, P0652.1, P0652.2, P0652.3, P0653.1, P0653.2, P0653.3, P0654.1,
  P0655.1, P0656.1, P0657.1-P0657.3
- 2026-12-24 (R-2N7QS, R-EYM56): the maintainer decided to correct rule texts that contradict each other. These two said
  that the generic notice is the only report of a cut-off transfer, while R-6YTCT, R-DYVZK and the app report a cut-off
  attachment upload by file name, because an attachment must never disappear silently (R-EDBS2). For those uploads it
  overrides the choice of 2026-11-12 that nothing tracks its own fate across a reset. Source: triage outcome
  `reset-upload-report-rules-conflict.md`, plan `rules-terminal-and-agents`.
- 2026-12-26 (R-2N7QS, R-W9SPS, R-RY0KN): The window still tracks no session action across a reset, as decided on
  2026-11-12. The helm saves late failures and unconfirmed outcomes in Notifications independently of the window. Late
  Delete and Replace notices had already made the unqualified rule about per-action reports inaccurate. The maintainer
  confirmed that only outcomes after the reply bound get these entries in plan `late-action-bell-notifications`, for the
  TODO "Report late failures and unconfirmed outcomes of Stop, Restart, Rename, and session creation in the
  Notifications bell." See also the council's recommendation in
  `product-council/decisions/2026-12-25-deletes-finish-or-say-why-review.md`, question 2.

## One GUI at a time

- 2026-11-12 (R-JF0J0, R-D7EJM, R-H8XBP, R-HCTK3, R-8TQGA, R-3CSGD): the maintainer decided that a helm accepts one UI
  at a time and enforces it through the seat, replacing the best-effort support for several GUIs at once that had been
  confirmed on 2026-10-01; that a displaced window goes inert until the user takes the seat back, that only the helm's
  word counts as a takeover, that agent approvals follow the seat, and that seat enforcement, but not the single-UI
  assumption, may be deferred if it gets complicated. The paragraph that follows the decision in the text, undated,
  explains that with the helm embedded in the app a second UI cannot arise today, so the seat is enforced for a future
  remote helm and exercised by the test harness; source: P0659.1, P0659.2, P0659.3, P0659.4, P0659.5, P0659.6, P0660.1

## Hosts and host entries

- 2026-12-27 (R-Q69SB) The maintainer's “Clear stale Always update failures after an import” follow-up covers an import
  that preserves this machine's opt-out. The preference can still read off after replacement, so its value alone cannot
  tell the attention list when to retire the old failure.

- 2026-12-26 (R-MXNY1, R-8A4M7) The maintainer authorized these changes with the
  `host-setup-update-and-uninstall-follow-ups` plan. A container host's address may start reaching a different account.
  **Keep sessions running** applies only to the machine and account whose warning was shown. A later check that can't
  read the setting no longer dismisses a confirmed warning.

- 2026-12-20 (R-EGQGR, R-6HA0W, R-JKZVP) The maintainer confirmed that a sandbox found suspending is still possibly
  billing. Hosts shows **Suspending…** with the observation time, without attributing the request or raising an
  attention problem. A confirmed missing or terminated sandbox is no longer running even though its host still needs
  Delete.

- 2026-09-28 (R-EMX7P, R-F39XV): the maintainer confirmed that session-management operations on one host may wait for
  one another, and that editing a host's registration may wait for an install or update on that host; source: P0594.1,
  P0594.2
- 2026-10-01 (R-RZ399, R-HHDYN): the maintainer confirmed that removing the host is the general remedy for a host that
  only crowds or clutters what the helm and GUI show, while a host must still never compromise the helm, corrupt its
  state or affect other hosts; source: P0675.1, P0675.2
- 2026-10-10 (R-MXNY1, R-N4JZD, R-T9NMW, R-NQMYN, R-505C2): the maintainer confirmed that a host entry is one logical
  host whose approvals, settings and confirmed operations follow it across destination and identity changes, with agent
  host edits and removals refused when the destination changed, and settings kept across a destination change, while
  adopting a new identity still resets the permissions and the New dialog's defaults stay tied to the install the user
  saw; source: P0045.1, P0045.2, P0045.3, P0045.4, P0045.5
- 2026-10-10 (R-NE2D6, R-JY959): the maintainer confirmed two accepted effects of a hostile host: a terminal slowed or a
  viewer's memory exhausted through the bundled terminal library, and a supervisor filling the helm's log; source:
  P0677.1, P0677.2
- 2026-12-08 (R-JPHQX, R-EQYJ5): decided that an environment host's failed resume, stopped or failed-to-delete
  environment, undelivered credentials and failed tunnels are attention problem rows and its deletion a working Deleting
  row, as the code shows, settling the open question between P0300.1 (resume and tunnel failures only) and I0786.4 (the
  further conditions not classified yet); source: resolved on the maintainer's behalf 2026-12-08, at their request, as a
  question needing no product judgment
- 2026-12-08 (R-M8TK3, R-936S3): decided that an update-reminder dismissal does not track the helm's build, since a helm
  on another build starts a new UI session anyway, settling the open question between P0303.2 (a helm build change ends
  it) and I0787.3 (no helm-build condition); source: resolved on the maintainer's behalf 2026-12-08, at their request,
  as a question needing no product judgment
- 2026-12-08 (R-6HYTC, R-VE1SC): the maintainer decided that on macOS a shared SSH connection whose socket cannot fit
  for the longest supported usernames (up to 20 characters) may run unshared, without interactive sign-in, choosing
  minimum complexity for such rare names, settling the open question between P0694.1, P0695.3 (such usernames must work
  wherever Farhelm places sockets) and I0283.4 (a connection whose socket cannot fit runs unshared); source: maintainer
  decision 2026-12-08
- 2026-12-08 (R-K0SBY): the maintainer decided that after a cancelled, expired or failed sign-in the host waits for an
  explicit retry even across a helm restart, settling the open question between P0696.2 (the host waits for an explicit
  retry) and I0294.3 (the attempt freezes until Retry or startup); a restarted helm still tries the host again, a known
  gap for a later code change; source: maintainer decision 2026-12-08
- 2026-12-08 (R-JPHQX, R-EQYJ5): the maintainer decided that **Credentials not delivered** is a problem row on any host
  Farhelm delivers credentials to, an ordinary SSH host as well as a sandbox or container, amending the decision above
  that listed it only among an environment host's own trouble; R-JPHQX and R-EQYJ5 were reconciled per R-4DGJ9; source:
  maintainer decision 2026-12-08, planning of ssh-host-credentials
- 2026-12-13 (R-8E43S, R-X43PM): the maintainer approved narrowing two host rules to what the panel does. R-8E43S
  promised the panel never installs or updates a supervisor on the helm's own machine, but the installed desktop app's
  local row offers Update for the app itself (R-TSR6T); the rule now says the panel never installs one there and remote
  host Update never does. R-X43PM refused any host whose supervisor reports no install identity, while unowned and
  protocol-skewed hosts without one still register (R-DMXPN, R-FG2Z5); it now covers only a host owned by another helm;
  source: the maintainer's planning answers of 2026-12-13 for the `spec-text-accuracy` plan (triage outcome
  `trailing-spec-text-product-parts.md`).
- 2026-12-13 (R-2CZJV, R-JPHQX, R-X9NQB, R-EQYJ5, R-B3HPR, R-JP9V3, R-WTKZZ): the maintainer decided that a host in
  protocol skew whose required Update is on offer stays a required Update row in the attention list even when
  **Credentials not delivered** or an unacknowledged setup or Update warning is also present, amending the 2026-12-08
  decision above that made undelivered credentials a problem row on any host. Such a host cannot reconnect to take its
  credentials until it is updated, and as a problem row it lost **Update required**, the line saying its sessions stay
  unreachable, and its place in Update all and Always update. The warnings stay in Hosts details, and a setup or Update
  warning keeps the row's amber edge and accessible status. R-EQYJ5, R-B3HPR, R-WTKZZ and R-JP9V3 (a blocking red phase
  keeps its red beside undelivered credentials, as the triage decision asked) were reconciled per R-4DGJ9; source: plan
  `host-provisioning-and-creds-ui`, "Must change" items 9 to 11, approved on its planning questions page (triage outcome
  `trailing-ssh-creds-warning-masks-attention-and-update.md`).
- 2026-12-18 (R-FDMZZ, R-WTKZZ): the maintainer decided that Host settings becomes a split dialog in the style of
  Settings: a sidebar lists Connection, Appearance, Checkouts, Permissions and Credentials in their existing order, one
  section shows at a time, the checkout folder and the credentials get Discard and Save pinned in the footer, and those
  two sections carry an unsaved dot. R-FDMZZ now names the sidebar and the shown section's heading among what stays put;
  R-WTKZZ's button is now the footer's Save rather than Save credentials, with the whole selection and delivery
  unchanged; source: maintainer decision 2026-12-18 on the planning questions page of `redesign-host-settings-dialog`.
- 2026-12-19 (R-9AFPY): The maintainer approved showing SSH’s own errors after a question, accepting that SSH may echo
  an answer in the local GUI and Copy. Farhelm never saves the answer to scrub it from output. Source is the
  host-connection-diagnostics plan.
- 2026-12-19 (R-H3RQE): The maintainer approved displaying and copying the actual command error, even when a script
  prints sensitive text or SSH has asked a question. Farhelm omits credentials it supplies and keeps these details out
  of agent replies and logs. Source is the host-connection-diagnostics plan.
- 2026-12-19 (R-9AFPY): The maintainer extended the local display of SSH errors after a question to Add host, Setup,
  Update and Uninstall preflights. This includes Copy where already offered. Source is decision 2 of the redaction-audit
  plan.
- 2026-12-19 (R-JP9V3): The maintainer approved showing bounded, escaped stderr and exit status for non-secret delivery
  commands and the kind and location of settings parse errors. Secret values and file contents stay out of the warning.
  Source is decision 3 of the redaction-audit plan.

- 2026-12-19 (R-G8CKR, R-FDMZZ, R-48RSY, R-MQYRV, R-35CEX, R-JPHQX): the maintainer added Tunnels after Credentials for
  ordinary SSH hosts, with the same explicit Save, unsaved dot and pinned actions. Loopback on a shared host admits
  other accounts too, so the section warns about that access. A tunnel failure on a connected SSH host now warrants the
  same attention row as on an environment host. Source: `ssh-host-outbound-tunnels`, decisions 1, 5 and 6.
- 2026-12-24 (R-FDMZZ): the maintainer approved that Connection carries the unsaved dot too, while an open Destination
  or Alias field holds unsaved typing or its save is out. Those fields keep their own Save, so the footer still offers
  Discard and Save only for the other three sections. Source: triage outcome
  `trailing-host-settings-connection-sidebar-omits-unsaved-dot.md`.
- 2026-12-24 (R-NEN0F): the maintainer approved wording the choice about a changed identity by kind of host, because
  only an ordinary SSH host has a destination to fix. When Farhelm asks, and that it never merges silently, stayed as
  they were. Source: plan `host-settings-keep-edits` (triage outcome `sandbox-identity-advice-names-ssh-settings.md`).
- 2026-12-24 (R-48RSY): the maintainer approved that an open Destination or Alias field keeps its text when Host
  settings change the section themselves, to show why a switch or icon choice was refused after a close. Only the user's
  own switch away from Connection cancels an idle field. Source: triage outcome
  `host-switch-refusal-after-settings-close.md`.
- 2026-12-24 (R-8NGCK): the maintainer decided that a Tailscale node name is the unique one Tailscale assigned ("Prefer
  Tailscale's own unique name"), accepting that hosts added under the other name need their address edited. Until then a
  short name also matched the hostname a machine reports for itself; source: triage outcome
  `tailscale-short-name-matches-self-reported-name.md`
- 2026-12-25 (R-S6JK2, R-8NGCK): the landing monitor, answering for the maintainer, accepted a gap this leaves: a
  Tailscale host that holds containers or recipe images can't have its address edited, so one saved under another name
  than Tailscale's is reachable again only once its machine is renamed there. The refusal names that way out. Allowing
  the address change when the saved name finds no machine was the rejected alternative, because a mistyped address could
  point the host at another machine; source: the answered question of the `trust-stays-with-its-machine` plan. The
  confirmed address change (R-ZXKT0) then narrowed the gap to hosts with no recorded machine and account.
- 2026-12-24 (R-REZPK): the maintainer decided that adding, updating, removing and resuming a host work from its real
  state and never leave the user stuck, so sign-in shows Tailscale's browser-check link and waits for the user. A host
  can send any Tailscale link, and the maintainer decided that Farhelm shows it and says that the host sent it; source:
  triage outcome `tailscale-ssh-browser-check-link-hidden.md`, planned in `ssh-sign-in-completes`.
- 2026-12-24 (R-MXNY1, R-HG9BC): the maintainer decided to fix the cases where Farhelm acts on a machine it did not
  check. Setup and Update of a Tailscale host now stay on the peer checked at confirmation, as Uninstall does, which
  adds to R-MXNY1's exceptions; source: triage outcome `tailscale-setup-reresolves-peer-each-step.md`, planned in
  `ssh-sign-in-completes`.
- 2026-12-24 (R-SD8RV): the maintainer accepted that SSH's own words, and the names suggested for an ambiguous Tailscale
  name, can show the address of a host that has an alias, also to agents; source: triage outcome
  `ssh-destination-shown-behind-alias.md`, planned in `ssh-sign-in-completes`.
- 2026-12-24 (R-QPEP8, R-NEN0F, R-FS03P, R-B6TC1, R-XJVWX): the maintainer decided that Farhelm remembers on the host
  entry that another Farhelm manages it, and that a supervisor reports its owner even when it refuses a helm for its
  protocol version. Until then a helm learned of the owner only on its own protocol version and forgot it at every
  start. Asked whether the user's own Update should still work on such a host when the two versions can't talk, the
  maintainer chose "Keep Update as it is": taking over is impossible there, so refusing would leave no way forward.
  Hosts and the button's hover name the other Farhelm instead. Source: the triage outcome of
  `older-protocol-host-hides-other-owner.md`, plan `hosts-reconnect-with-reasons` and its planning question on updating
  a host that another Farhelm manages.
- 2026-12-24 (R-X9EF2, R-B6TC1): the maintainer decided that host commands which have to wait for a launch are disabled
  while it runs and name it, as Suspend and Resume are; source: the triage outcome for
  `host-command-refusal-hidden-from-rail`.
- 2026-12-24 (R-1AZV3): the maintainer decided that an action that fails, is refused or is dropped says so where the
  user is looking, or in a notice if they moved on; for a message that shows only in Hosts, a notice opens Hosts;
  source: the triage outcomes for `refused-host-setup-silent-from-rail` and `host-command-refusal-hidden-from-rail`.
- 2026-12-24 (R-9ZQ3Y, R-X9EF2): the maintainer decided that an action that is refused or dropped says so where the user
  acted. Sign in is therefore unavailable, with the reason, while a session launch is pending; letting it run then was
  the alternative and was not taken. The plan applied the same to another request for the host in flight and to a check
  that has not finished its own sign-in, but not to a run that is going on, which may need the sign-in. R-X9EF2, which
  already named the other changes that wait for a launch on any host, now names Sign in too; source: the triage outcome
  for `sign-in-button-silent-during-launch` and the `screen-readers-hear-changes` plan.
- 2026-12-26 (R-6V03Q, R-13RXQ, R-1AZV3, R-JPHQX, R-2CZJV, R-X9NQB, R-XJVWX): the maintainer authorized the spec changes
  in the `host-setup-update-and-uninstall-follow-ups` plan. Failed and uncertain uninstalls join setup and Update
  failures on the avatar and in the attention list. A required Update keeps its button. Adopt clears a failed
  uninstall's mark only while that run is still the latest. A refusal before the run starts keeps its dialog or notice.
- 2026-12-26 (R-8NGCK): the maintainer narrowed the 2026-12-24 decision to the user's own tailnet. A short name could
  otherwise choose another tailnet's machine for SSH sign-in. That machine needs its full Tailscale name or IP, as does
  any machine when Tailscale assigns names but the helm cannot identify the local tailnet. Where Tailscale assigns no
  names, reported hostnames still work except for machines marked as outside the tailnet. The maintainer approved
  showing possible replacements for the user to verify, including when a shared machine has the old name. Source: plan
  `tailscale-short-name-scoping`.
- 2026-12-26 (R-SD8RV): the maintainer extended the 2026-12-24 exception for ambiguous names. Even behind an alias,
  candidates can appear wherever the refusal does, including in replies to agents, when only a shared machine matches,
  when the local tailnet is unknown or when local machines report an unmatched name. Source: plan
  `tailscale-short-name-scoping`.
- 2026-12-26 (R-S6JK2): the maintainer accepted a limit on the rename remedy recorded on 2026-12-25. For a container
  host with no recorded machine and account, a rename cannot restore a saved short name for a shared machine or make an
  unknown local tailnet identifiable. **Forget this host** drops Farhelm's records of the host, containers and recipe
  images without cleaning up the machine. Source: plan `tailscale-short-name-scoping`.

- 2026-12-26 (R-08DR0, R-JPHQX, R-ER9V6) The maintainer adopted recommendation 3 in
  `product-council/decisions/2026-12-26-host-settings-keep-edits-review.md`. Reconnecting cannot recover work stored
  only in a deleted sandbox or container. Once the provider confirms it's gone, the session card and Hosts lead with
  deleting the host. Delete still asks for confirmation. A failed check, uncertain account access or a pending create
  leaves the ordinary retry advice in place.

- 2026-12-29 (R-08DR0, R-JPHQX) When SSH reaches a host but Farhelm is stopped or missing there, the session card and
  attention list say so and point to **Update** on entries it accepts. **Unreachable, retrying** and the promise to
  reconnect told the user to wait even after a remote Mac rebooted, when nothing would start Farhelm until the user
  chose **Update** (R-6CS4N). Source: plan `host-ssh-error-clarity`.

## Host setup and provisioning

- 2026-12-26 (R-DS5H8, R-Q8HQG): The maintainer adopted Q4 of
  `product-council/decisions/2026-12-25-launch-answers-tell-the-truth-review.md`. A lost create reply leaves open
  whether the session started. Cleanup can fail even after removing the machine. Tell the user about both outcomes and
  where to check before acting again. Successful cleanup stays outside this change.

- 2026-12-26 (R-D9RM5, R-8E8F5): the maintainer chose to say at uninstall which credential files may stay on the host
  and how to clear them first, rather than remove them. Source: triage outcome `uninstall-leaves-tokens-unmentioned.md`.
- 2026-12-26 (R-D9RM5, R-8E8F5): the uninstall question and notice say what this Farhelm forgets as well as what stays
  on the host, because "data kept" could be read as keeping the host's settings and ended sessions in the app. They make
  no promise of restoration. Source: triage outcome `uninstall-hides-lost-settings-and-sessions.md`.
- 2026-12-26 (R-XTWEW): The maintainer accepted that a login forced to run Farhelm's proxy can no longer connect. The
  SSH server skips the requested command, so the helm has no start marker to distinguish the proxy's reply from shell
  startup output. Source is the `ignore-remote-shell-startup-banners` plan.
- 2026-09-28 (R-PQN2N, R-HNJRC, R-CAMDZ, R-JHYJ3, R-TXR86): the maintainer confirmed the hosts panel's setup, Update and
  uninstall as the supported way to manage a remote supervisor, every other setup as best effort, the desktop-app Mac
  refusal without a workaround, setup owning its layout, and steps judged by the results their commands report; source:
  P0705.1, P0705.2, P0705.3, P0705.4, P0705.5
- 2026-10-01 (R-AZHTV): the maintainer confirmed that provisioning payload transfers have no fixed overall time limit
  and time out only on stalls, as an exception to the slow-host rule; source: P0611.1
- 2026-10-10 (R-7FE3N, R-5MX6K): the maintainer confirmed that Farhelm's units use the `simple` service type with one
  start command, and that setup and uninstall refuse a unit changed to another type, best effort; source: P0708.1,
  P0708.2
- 2026-10-11 (R-FSTTT): the maintainer confirmed that switching a host to a best-effort setup during a panel run is best
  effort too; source: P0707.1
- 2026-10-14 (R-8PRTJ): the maintainer confirmed that hand-editing a Farhelm service unit or launchd plist voids the
  ownership and refusal guarantees for it; source: P0706.1
- 2026-11-11 (R-YWC78): when uninstall's tmux step was removed, the maintainer accepted that an earlier release's
  private tmux server that outlived a supervisor stopped before uninstall keeps running; source: P0028.4, I0780.5
- 2026-12-08 (R-88WM4, R-M56KF): decided that container bases offer no Build, Rebuild or Retry, since a snapshot build
  runs on Tensorlake, settling the open question between I0650.19 (Build, Rebuild and Retry are available for every
  base) and P0055.3, P0074.2 (container bases are Podman-only and the row promises nothing for a base Tensorlake cannot
  run); source: resolved on the maintainer's behalf 2026-12-08, at their request, as a question needing no product
  judgment
- 2026-12-08 (R-D9RM5, R-8TA7N): the maintainer approved that remote uninstall ends agent hosts as well as terminal
  hosts, through the same `stop-terminal-hosts`, and keeps the lib directory when either kind cannot be confirmed ended;
  before agent hosts, these rules named terminal hosts only; source: plan directly-integrated-harnesses-acp, "Must
  change" item 11, approved on its planning questions page
- 2026-12-09 (R-D9RM5): uninstall's plan step that stops the supervisor became "Stop the supervisor and its terminal and
  agent hosts" (it was "Stop the supervisor and its terminal hosts"), and the rule now names agent hosts beside terminal
  hosts. The step ends agent hosts too since they were added, so a label naming only terminal hosts would have said less
  than the step does; an earlier draft of the change kept the label and had the rule say so outright, and naming both
  kinds was found simpler than a promise that the label leaves some out; source: second review of PR 1 of plan
  directly-integrated-harnesses-acp.
- 2026-12-13 (R-R4XDT): the maintainer approved that automatic updates are planned and started one host at a time, while
  admitted update runs may overlap up to the helm's fleet-wide limit of concurrent provisioning runs; the rule had said
  the updates themselves ran one host at a time, and the new wording restores the 2026-09-07 confirmed decision's "plan
  and start"; source: the maintainer's planning answers of 2026-12-13 for the `spec-text-accuracy` plan (triage outcome
  `trailing-spec-text-product-parts.md`).
- 2026-12-13 (R-WWEPC, R-AHFM9, R-N7GHQ, R-R4XDT, R-5PK8W): the maintainer approved the helm's fleet-wide provisioning
  concurrency limits as the one exception to "other hosts never wait": up to four interactive runs (setup, manual
  Update, uninstall, Tensorlake setup, new environment launches), up to four probes or planning checks, and automatic
  updates one host at a time in a slot of their own. Admitted automatic updates therefore no longer overlap each other
  (apart from the exception below), which narrows the R-R4XDT entry just above; R-R4XDT's new wording follows from this
  approval, not a separate one. Before this, automatic updates took the same four run slots as interactive work, so a
  few slow background updates could stall every setup and new environment launch in the fleet; source: plan
  `host-provisioning-and-creds-ui`, "Must change" items 5 to 7, approved on its planning questions page (triage outcome
  `trailing-provisioning-run-cap-blocks-other-hosts.md`). One exception was decided during execution: an update whose
  SSH sign-in the user has just answered starts at once beside the automatic update holding the slot, still without an
  interactive slot, so automatic updates can overlap by one per sign-in answered meanwhile. Waiting for the slot would
  let the answered sign-in lapse (it stays usable for about a minute) and ask the user again, once per host ahead of it,
  and keeping it alive would have needed connection-keeping code and a waiting order this plan did not set out to build;
  R-8R68W keeps its promise that answering lets the update run, with no repeat-sign-in caveat; source: the landing
  monitor's answer of 2026-12-13, on the maintainer's behalf, to the plan's blocked question (the plan's "Decisions").
  On 2026-12-14 the exception's wording in R-R4XDT, R-WWEPC and R-5PK8W was widened to match the code: any sign-in check
  that succeeds for a host waiting on an automatic update starts that update early, including one where nobody was asked
  because the host's key became usable meanwhile, so automatic updates can overlap by one per such check. Telling an
  answered check from an unanswered one would have needed new code for a rare case whose overlap is the same kind
  answered sign-ins already cause; source: the landing monitor's answer of 2026-12-14, on the maintainer's behalf, to
  the plan's second blocked question (the plan's "Decisions"). On 2026-12-14 the R-WWEPC summary was tightened from
  "interactive provisioning" to "interactive provisioning runs" so it matches the detail's shared four-slot probe limit;
  source: the maintainer's review of the landed `host-provisioning-and-creds-ui` plan.
- 2026-12-13 (R-H5QV0, R-V1F7P, R-4S0RT): the maintainer approved three sandbox-session rules matching what Farhelm
  does. Only the user's launcher paths skip the sandbox question through "Create Tensorlake sandboxes without asking",
  while an agent's new-environment launch confirms through its approval card (R-VC2HW). A bulk Delete row whose reply
  reaches the 20-second bound settles quietly and holds back that environment's later rows with a carries-on notice,
  which the rule had not described. A failed sandbox deletion shows Retry in Hosts, while the sidebar's attention area
  shows the reason and opens Hosts; source: the maintainer's planning answers of 2026-12-13 for the `spec-text-accuracy`
  plan (triage outcome `trailing-spec-text-product-parts.md`).
- 2026-12-13 (R-M56KF): the maintainer approved naming the Tensorlake snapshot actions (Build snapshot, Rebuild snapshot
  and Retry) as the ones a container base does not offer, so that the 2026-12-08 decision above is not read as
  withdrawing the per-place container image Rebuild that R-7Y32C and R-S3PE0 govern; source: the maintainer's planning
  answers of 2026-12-13 for the `spec-text-accuracy` plan (triage outcome `trailing-spec-text-product-parts.md`).
- 2026-12-21 (R-7Y32C, R-T3ZJC): In the planning answers for `recipe-place-readiness`, the maintainer chose separate
  rows under each recipe for the Tensorlake account and each eligible container host. Each row shows readiness, the
  reason when unavailable and the action for that destination.
- 2026-12-21 (R-1FQYB, R-NHF77, R-H5QV0, R-HW2HV, R-2BNDN) In `environment-create-consent`, the maintainer approved
  asking about possible billed work even when a prepared snapshot looks fresh. The displayed size limits preparation
  too. A session never starts a missing software build. Add can if the offer covers it. A launcher skip lasts one
  attempt, and the helm rechecks skips for launches, Add and setup reruns. Agents still need their own Allow.

- 2026-12-21 (R-HW2HV, R-1FQYB, R-B2292) In `sandbox-create-flows`, the maintainer chose a shared creation summary with
  separate controls. Standalone sandboxes stay until manually deleted. A session sandbox goes with its last session.
  Explain the applicable disconnected timeout, the configurable connected default and continued storage charges during
  suspension. The preparation step also names rebuilds as a reason to prepare again.

- 2026-12-24 (R-QS055): the maintainer chose "Say it, with the administrator's command": setup on Linux says that
  sessions may end at logout when lingering is refused, and a run that could not turn it on gives the command. Before,
  both said only that the supervisor starts at login instead of at boot, which hid that closing the app could end the
  sessions there. The plan leaves the command out of the question, since nothing has been refused yet then; source:
  triage outcome `refused-linger-setup-hides-session-loss.md`, "Always show it or say so".
- 2026-12-24 (R-39HEM, R-1JVBZ, R-V0PFN, R-67TBP): the maintainer decided that a host on another protocol version is
  never updated automatically unless this Farhelm has connected to it, and not once another Farhelm is known to manage
  it. Until then an older protocol alone made a host eligible, so one Farhelm could replace the software on another
  one's host without a click and lock that one out until it was updated too. Asked whether the remote hosts already in
  use may go on being updated when the release with this rule first starts, the maintainer chose "Yes, keep updating
  them". That accepts that a host which another Farhelm took over before then can still be updated once. The user's own
  Update was kept (R-QPEP8). Source: the triage outcome of `older-protocol-host-hides-other-owner.md`, plan
  `hosts-reconnect-with-reasons` and its planning questions.
- 2026-12-24 (R-5PK8W): the summary no longer lists probes among the things automatic updates cannot starve. The
  approval of 2026-12-13 gave automatic updates a separate place for their runs only; their planning has always shared
  the four places for checks (R-WWEPC, whose summary was corrected the same way on 2026-12-14). The maintainer decided
  that rules that are wrong or contradict each other are corrected; source: triage outcome
  `trailing-r-5pk8w-still-promises-probe-isolation.md`, plan `rules-hosts-and-app`.
- 2026-12-26 (R-ADE27, R-QS055, R-NQMYN, R-6V03Q, R-13RXQ): the maintainer authorized keeping setup and Update warnings
  on the host in `host-setup-update-and-uninstall-follow-ups`. A successful run folds its row, which could hide the only
  warning that sessions might end at logout. The warning and its dismissal survive a restart. A clean run or adopting a
  new identity clears the warning. A change to the warning text brings it back, so a different administrator's command
  won't go unseen.
- 2026-12-26 (R-JPHQX, R-2CZJV, R-X9NQB, R-XJVWX, R-M8TK3): in `host-setup-update-and-uninstall-follow-ups` the
  maintainer authorized treating an undismissed warning from a finished setup or Update as a problem in the attention
  list. A required Update still takes precedence and keeps the amber edge and accessible warning. Closing the list still
  dismisses only optional Update reminders, for this UI session.
- 2026-12-28 (R-WWEPC, R-5PK8W): the maintainer's request in `isolate-automatic-host-checks` supersedes the shared
  planning limit from 2026-12-13 clarified on 2026-12-24. Slow automatic checks could occupy all four places before a
  manual setup, Update or Uninstall could start checking another host. Scans and checks after sign-in now share their
  own bounded set of places so they can proceed together. The run limits stay the same.

## Local install and uninstall

- 2026-09-28 (R-JWE42): the maintainer confirmed that the installer and `farhelm uninstall` must always leave a correct,
  defined state when a run is interrupted at any point or two runs overlap; source: P0114.1
- 2026-10-11 (R-FTED3): confirmed that `farhelm uninstall --dry-run` blockers are ownership, recognition and ambiguity
  refusals, not predictions about locks held at preview time; source: P0104.3
- 2026-10-11 (R-1Y4MZ): confirmed by the maintainer that a run killed between two adjacent atomic writes may leave state
  that rerunning the same command repairs, and that this is an accepted stopped-partway state; source: P0116.1
- 2026-11-15 (R-8QWNH): the maintainer decided to defer Linux installation and updates for the desktop app beyond the
  GPUI migration; source: P0085.3
- 2026-12-08 (R-PWT2K): decided that the docs website's uninstall pages, linked from its Install page, satisfy the rule
  and that the rule stops naming `docs/install_uninstall.md`, settling the open question between P0084.4 (installation
  instructions must link that file) and the website's Install page, which links its own uninstall pages; source:
  resolved on the maintainer's behalf 2026-12-08, at their request, as a question needing no product judgment
- 2026-12-08 (R-V7BFG, R-YMYVG): decided that a custom agent's conversation reporter stays silent and exits 0 through
  the Mac forwarder even when the forwarder itself fails, as an exception to passing streams and exit status through,
  settling the open question between I0837.3 and I0741.6 (pass everything through, no exception) and the forwarder's
  quieting, which serves P0434.2's silent reporter; source: resolved on the maintainer's behalf 2026-12-08, at their
  request, as a question needing no product judgment
- 2026-12-08 (R-1FC7C, R-ZATXP, R-ZM85R): the maintainer accepted, with no code change, that another local account that
  can open `~/Applications` can hold the installation lock and block the user's installs, updates and uninstall, on the
  principle that the desktop installer primarily targets single-user systems: that never allows leaving a
  security-critical property out, but an edge case like this one is acceptable; preferred over a notice for a lock busy
  for long, or a second lock only the user can take; source: maintainer decision 2026-12-08
- 2026-12-24 (R-VXAVN, R-VNP95): the maintainer accepted that uninstall on a Mac recognizes an open app before it stops
  the supervisor only by the locks of the two data folders it knows. An app that uses neither is noticed after the stop
  at the earliest, and only if it holds its version's lock. The decision does not cover an app that holds no such lock.
  The rules had promised that an open app always refuses the uninstall with nothing stopped; source: triage outcome
  `uninstall-stops-supervisor-before-noticing-app.md`, plan `rules-hosts-and-app`.

## Managed checkouts

- 2026-10-11 (R-CAKMB, R-NCW8M, R-469DZ, R-K281D, R-QQNRA): the maintainer confirmed Farhelm's dedicated ownership of
  its managed checkouts, checkout roots, trash and spare container; that out-of-band manipulation of those paths
  (snapshot restores, kernel-level overrides, uncommon filesystems such as FAT) is unsupported and not defended against;
  that the foreign-replacement guard covers ordinary replacement but not its own check-then-move window; that the
  acceptance does not reach the state directory, the installation or the other ownership checks; and that ordinary
  reboots and remounts on btrfs, NFS and overlayfs stay supported; source: P0703.1, P0703.2, P0703.3, P0703.5, P0703.6.
- 2026-10-21 (R-AT4SS): the maintainer accepted that the foreign-replacement guard does not extend inside
  `.farhelm-spares`, so Farhelm may adopt and delete anything there it did not put there; source: P0703.4, P0189.5.
- 2026-10-22 (R-CNXHS): the maintainer confirmed that a checkout root reachable from more than one host is unsupported
  and not detected; source: P0704.1.
- 2026-10-22 (R-WW17C): the maintainer confirmed that a checkout recorded and still observed without a creation time is
  unconfirmed: Delete releases it unarchived with a notice, the trash never deletes it, and its agent trust is the
  user's opt-in; source: P0193.3.
- undated (R-CNYS2): the implementation spec's statement of where checkout settings are made (Settings for the default
  folder and all-hosts command, host settings for each host's folder, per-host commands command-line only) was the same
  promise as the product spec's and was folded into R-CNYS2; its pre-minted ID R-ZP6WB was never used; source: I0703.3.

retired: R-ZP6WB

- 2026-12-08 (R-HHXP7, R-63DS4): decided that a failed trash read does not end the rechecks of a removing host, which go
  on every few seconds until a listing reports completion, settling the open question between P0197.2 (rechecks until
  completion) and I0423.2 (a failed read pauses them); the code still pauses after a failed read; source: resolved on
  the maintainer's behalf 2026-12-08, at their request, as a question needing no product judgment
- 2026-12-08 (R-Z7E2H, R-MM3BQ): decided that the row outline flying into the trash before the wiggle stays the intended
  archive cue, with the wiggle alone an unfinished step, settling the open question between P0198.1 (the outline flies,
  then the can wiggles) and I0424.15 (the flight not built yet); the code plays only the wiggle until an overlay above
  the sidebar exists, and no code change is asked for now; source: resolved on the maintainer's behalf 2026-12-08, at
  their request, as a question needing no product judgment
- 2026-12-08 (R-20EX4, R-P0G71): the maintainer approved that a directly integrated agent's checkout preparation (clone,
  spare take, post-clone command) runs non-interactively, with Git's terminal prompts off and its output shown as
  notices before the agent's protocol takes over the pipes, since such a session has no terminal; source: maintainer
  decision 2026-12-08, on the planning questions page of the `directly-integrated-harnesses-acp` plan
- 2026-12-10 (R-20EX4, R-P0G71): the maintainer approved, word for word, that a directly integrated agent's checkout
  preparation notices show while the agent starts and on failure and are hidden once it is ready, rather than filtering
  the output's text or folding it into a drawer of its own. The details add that a lost connection hides them as being
  ready does, and that an earlier run's notices stay hidden after a Restart; source: maintainer decision 2026-12-10,
  planning of acp-agent-ready-cue
- 2026-12-13 (R-QQNRA): the maintainer approved narrowing the 2026-10-11 confirmation that ordinary reboots and remounts
  on btrfs, NFS and overlayfs stay supported to checkouts recorded with a creation time. A checkout recorded before
  creation times were stored keeps the inode-and-device comparison (R-FE45V), and one on a filesystem reporting no
  creation time stays unconfirmed (R-WW17C), so a device-number change across a reboot or remount refuses those rather
  than guessing; the confirmed decision's other parts stand (R-4DGJ9); source: the maintainer's planning answers of
  2026-12-13 for the `spec-text-accuracy` plan (triage outcome `trailing-spec-text-product-parts.md`).
- 2026-12-13 (R-20EX4): the maintainer approved, word for word, bounding a directly integrated agent's live startup
  notices and, when capped output then fails or ends before the agent opens, appending an omission notice and the
  trailing output lines so the failure reason still shows; the same text records that a bounded prefix of the current
  run's notices is kept ahead of a long conversation replay. Before it, the notices stopped silently at 40 lines, so a
  verbose post-clone command that failed showed its progress but not its error; source: the maintainer's planning
  answers of 2026-12-13 for the `direct-agent-startup-and-replay` plan (triage outcomes
  `trailing-checkout-hook-output.md`, `trailing-replay-startup-notices.md`).
- 2026-12-14 (R-20EX4, R-8SQ2T): the summary and detail now say the omission notice comes only when lines are left out.
  When capped output is only a few lines over the bound, the trailing lines already show everything past it, and the
  code adds no notice, as R-8SQ2T says; the approved guarantee that the failure reason still shows is unchanged; source:
  spec-compliance review at the landing of the `direct-agent-startup-and-replay` plan.
- 2026-12-17 (R-SD38R, R-DK175): the maintainer confirmed amending the Trash confirmations' focus rule to follow the
  general rule that closing returns focus to where it was before: cancelling or dismissing the global "Delete all" or a
  host's "Delete all on" confirmation now returns focus there, judged from before the press for a click that focuses no
  control, rather than always refocusing the button that asked (which on macOS had never held focus). Both the global
  and the per-host confirmations changed together; source: the maintainer's planning answers of 2026-12-17 for the
  `trash-delete-all-cancel-focus` plan.
- 2026-12-24 (R-RAE6N, R-MYDGV, R-CH45P): the maintainer accepted as a known gap that old ready checkouts which Farhelm
  can't delete may add up on disk without a limit, for the few repositories where that happens, as an exception to
  R-CH45P's judgment that leftovers which add up are a leak. Until then, the first such copy that a cleanup failed on
  also stopped further preparation, which kept their number small; source: the maintainer's planning answers of
  2026-12-24 for the `checkout-spares-never-block` plan (question `undeletable-copies-add-up`, triage outcome
  `undeletable-spare-blocks-preparation.md`).
- 2026-12-24 (R-4D4AN, R-WC0GZ): a trash notice for a delete that got no cleanup report also goes once a later listing
  no longer has its checkouts. Before, only the host's removal or a later delete report ended it, so the warning could
  outlive the checkouts it was about until the app restarted. The maintainer accepted the known gap this leaves (R-77RVK
  has it); source: triage outcome `trash-delete-warning-never-clears.md` and the maintainer's planning answers of
  2026-12-24 for the `trash-counts-and-warnings` plan.
- 2026-12-24 (R-ADFJ2): the maintainer approved, word for word, that a bulk trash delete leaves out checkouts already
  being removed, and is unavailable when nothing else is listed. Before, it counted them and sent them again; one that
  finished before the user confirmed came back as a refusal that nothing cleared; source: triage outcome
  `delete-all-repeats-running-trash-removals.md` and the maintainer's planning answers of 2026-12-24 for the
  `trash-counts-and-warnings` plan.
- 2026-12-26 (R-GQKEJ, R-A06K5, R-05NVN, R-CAKMB): the maintainer confirmed that external dependencies created by a user
  or agent do not extend a managed resource's lifetime. This includes accepting that archiving a checkout can break
  linked worktrees and permanent deletion can lose commits stored only in that checkout. The decision applies to other
  managed session resources too. Source: triage outcome `trashed-checkout-breaks-its-git-worktrees.md`.
- 2026-12-26 (R-Y0FQK): The maintainer confirmed that “Start, and don't ask again on this host” approves the checkout
  shown with the question. A reconnect could change the folder while the user was reading the question, which names only
  the host. If the folder changes during a successful save, the host setting stays saved. The launcher reports both the
  save and the refusal to launch. Source: Q1 of the launch-answers-tell-the-truth review, adopted in the
  `hold-yolo-to-checkout` plan.

## Sessions list and session view

- 2026-11-15 (R-269TH): decided that the helm keeps the open session in every list reply while it exists and marks a
  reply cut before reaching it, so a filtered reply without the open session and without the mark means it was deleted
  elsewhere; source: P0351.6
- 2026-11-16 (R-G6GBH, R-PB3GC): decided that opening any session marks it seen, stale and ended sessions included,
  reversing the earlier rule under which automatic seen marking skipped stale and ended sessions; retired containerized
  sessions stay excluded because the helm refuses to mark them; source: P0317.2, P0317.3
- undated (R-FK99M): recorded as a maintainer-confirmed upgrade-compatibility decision that a retained legacy last
  selection counts as one visit until visit history exists; source: P0712.2
- 2026-12-08 (R-H5R6G, R-WA74T, R-FPE95): decided that holding the session list whole does not mean drawing every row:
  the client builds only the rows in view and a few beyond, every row stays reachable by scrolling, and assistive
  technology and the test bridge see only the built rows, settling the open question between P0285.1 (the client renders
  the whole list) and I0086.1, I0086.3 (virtualized rows); source: resolved on the maintainer's behalf 2026-12-08, at
  their request, as a question needing no product judgment
- 2026-12-08 (R-7X9TB, R-5T2HF): decided that a session from a helm that sends no activity stamp shows its age from its
  creation time, settling the open question within P0319.1 (which states both "show nothing rather than a guess" and the
  creation-time stand-in), on the side of its second reading and I0306.2; source: resolved on the maintainer's behalf
  2026-12-08, at their request, as a question needing no product judgment
- 2026-12-08 (R-G2CDR): decided that while a notice offering a failed or questioned launch is unopened, New and Clone
  stay available and bring back that waiting launcher with its draft and error, settling the question P0139 left
  unsettled (whether such a notice keeps New and other launches refused until opened); source: resolved on the
  maintainer's behalf 2026-12-08, at their request, as a question needing no product judgment
- 2026-12-08 (R-TSY1J): the maintainer approved leaving experimental directly integrated agents out of the empty-fleet
  Welcome pane's agent marks; source: maintainer decision 2026-12-08, on the planning questions page of the
  `directly-integrated-harnesses-acp` plan
- 2026-12-08 (R-2FVZK, R-X3YRS): the maintainer approved that a directly integrated agent's status after a supervisor
  restart comes back from its agent host's checkpoint and journal rather than from sampled screens, and that its switch
  to an unrestricted mode mid-session latches the same observed-YOLO shield a status-line reading does; source:
  maintainer decision 2026-12-08, on the planning questions page of the `directly-integrated-harnesses-acp` plan
- 2026-12-08 (R-0BN45, R-RSRBF, R-KXZG3): the maintainer approved scoping the PTY dimension, replay and scrollback-floor
  rules to PTY terminals and shell tabs, a directly integrated agent's surface replaying its bounded transcript on
  reconnect instead; source: maintainer decision 2026-12-08, on the planning questions page of the
  `directly-integrated-harnesses-acp` plan
- 2026-12-08 (R-X68AF, R-SEM24): the maintainer approved naming, beside a directly integrated agent's bare stored
  command (`agy acp`), the model, effort and mode Farhelm applies through the agent's protocol, in the details bar and
  the row's permission hover; source: maintainer decision 2026-12-08, on the planning questions page of the
  `directly-integrated-harnesses-acp` plan
- 2026-12-09 (R-X68AF, R-SEM24): carried the protocol-applied model, effort and mode of a directly integrated agent into
  both rules' summaries, and worded R-X68AF's detail for every permission hover of such a launch, since the hover names
  them whatever the mode, not only when guarded; source: maintainer decision 2026-12-08, approval 15 on the planning
  questions page of the `directly-integrated-harnesses-acp` plan
- 2026-12-10 (R-KAMR0): said in R-KAMR0's detail that for a directly integrated agent a prompt, a permission answer or a
  cancel counts as typing into its terminal and a change of mode or setting does not, and pointed to it from the
  summary, so that the product rule carries the clearing the maintainer approved on 2026-12-08 together with R-8XZ82;
  before it, only the helm's module rules (R-X79PX, R-QFDQ8) said so, and a reader of R-KAMR0 alone would think that, of
  what the user types or clicks in such a session, only a shell tab's input clears the mark; source: answered on the
  maintainer's behalf 2026-12-10 by the plans landing monitor, on a block of the `directly-integrated-harnesses-acp`
  plan
- 2026-12-10 (R-NDD3T, R-158VX): widened Error to a directly integrated agent whose program started but whose protocol
  session could not be opened or kept (a failed protocol start, a conversation a start or Restart could not continue, a
  Guarded launch the agent cannot guard, or the agent closing its output without exiting), shown with a message naming
  the cause and kept after the process ends; before it, both rules defined Error only as a process that could not start,
  so such a session would have read as Idle and then Exited; source: answered on the maintainer's behalf 2026-12-10 by
  the plans landing monitor, on a block raised while landing the `directly-integrated-harnesses-acp` plan
- 2026-12-11 (R-KAMR0, R-8XZ82): the maintainer approved that clearing a directly integrated agent's conversation (the
  `/clear` slash command) counts as the user's attention the way a prompt, a permission answer or a cancel does: it
  clears the session's blocked mark and withdraws its held alerts, while changing the agent's mode, model or effort
  still does not. Both rules name it beside the other three; source: maintainer decision at planning of the
  `acp-slash-commands` plan
- 2026-12-11 (R-X68AF, R-SEM24): reworded both rules to name the model, effort and mode Farhelm applied at launch rather
  than the ones its protocol applies, since the slash-command menu (R-QHC43) can change the model and effort during a
  run and the row and details bar keep naming the launch's, with the live ones in the session's status line only;
  source: the landing monitor's answer on the maintainer's behalf 2026-12-11 (a decision to revisit), to the block of
  the `acp-slash-commands` plan
- 2026-12-13 (R-S6QD9, R-ZYMSN, R-G6GBH, R-PB3GC, R-M47XV, R-QCJP5): the maintainer approved recording the helm's
  wall-clock time of each seen mark beside its activity stamp, and counting a session unseen only when its activity is
  newer than both, so activity a supervisor held back (R-3YG7J) and published after a mark no longer turns a watched,
  marked-read or newly unmuted session unread. Accepted with it: cross-machine clock skew between a remote host and the
  helm, and a refresh of the seen mark when the user leaves an open, seen, unmuted running session, which narrows the
  2026-11-16 decision that both automatic moments apply to every session; source: the maintainer's planning answers of
  2026-12-13 for the `notifications-and-activity-status` plan (triage outcome
  `trailing-activity-hold-marks-watched-unseen.md`)
- 2026-12-13 (R-S6QD9, R-ZYMSN, R-QCJP5): a seen mark taken while the session's host is not reachable (not connected, or
  connected but its latest session list not yet fetched) records no new mark time, keeping any earlier one, so activity
  from before it can still turn the session unseen once the helm catches up; rejected: always recording the mark time,
  which would let hours of unfetched output read as seen after an outage. Fails toward a false unread dot rather than a
  missed one; source: the landing monitor's answer on the maintainer's behalf 2026-12-13 (a decision to revisit), to the
  block of the `notifications-and-activity-status` plan
- 2026-12-13 (R-0SXN6, R-3VDST): the maintainer approved that Shift+F10 on a marked row, with two or more marked rows
  displayed, opens the combined marked menu beside the row, the keyboard counterpart of a right press, while the row's ⋯
  button keeps opening that row's own menu, as the code had already chosen; source: the maintainer's planning answers of
  2026-12-13 for the `terminal-tabs-menus-and-streams` plan (triage outcome
  `trailing-shift-f10-marked-row-opens-combined-menu.md`).
- 2026-12-13 (R-HT9A2, R-07RYQ): the maintainer approved giving the rename editor a body line that shows the current
  title escaped whenever escaping changes it, so a title carrying invisible or direction-changing characters stays
  visibly disclosed while the user edits its raw value, and ordinary titles keep the bare field; source: the
  maintainer's planning answers of 2026-12-13 for the `settings-dialogs-and-focus` plan (triage outcome
  `trailing-rename-dialog-no-escaped-title-view.md`).
- 2026-12-14 (R-X3YRS, R-XJB4D): a directly integrated agent's protocol evidence now also covers a switch to a mode that
  does not ask that was still unanswered when output was lost, which the supervisor counts as made (R-2G0T3), so the
  hover and screen-reader text say the agent reported such a switch or was asked for one and lost output, rather than
  claim a report it may never have made. Source: triage outcome `trailing-clear-setting-reply-lost.md`, plan
  direct-agent-clear-recovery, PR 04 (an executor decision from its code review).
- 2026-12-25 (R-X3YRS, R-XK5ZE): the evidence also covers a switch whose answer the user stopped waiting for, which the
  supervisor counts as made (R-3CZP5, R-HCKBW). The hover and screen-reader text now say that Farhelm never received
  confirmation, since no output need have been lost. Source: plan `stop-first-then-clear`.
- 2026-12-13 (R-X68AF, R-SEM24): the maintainer approved, word for word, describing the model, effort and mode that a
  directly integrated agent's row marks and details bar name as the ones Farhelm requested at launch rather than
  applied, because a model or effort the agent does not offer falls back to the agent's own with a warning (R-A6JEC,
  R-ZE9PQ), so the stored launch choices can name a model the agent never used; R-X68AF's detail now says so. Rejected:
  recording and showing the settings the agent actually took at launch, which would add state only to repeat what the
  session's status line already shows; source: the maintainer's planning answers of 2026-12-13 for the
  `direct-agent-surface-and-composer` plan (triage outcome `trailing-launch-settings-description.md`).
- 2026-12-20 (R-S63QS): the maintainer confirmed that the row menu and open-session top bar should both disable Stop and
  Stop and suspend with an offline explanation when the host is unreachable. Plain bulk Stop keeps its existing
  eligibility rules. Source: planning answers for `unify-session-action-availability`.
- 2026-12-24 (R-S4T8H, R-ZW3YM, R-KE5VJ, R-DKAHM, R-KGT1P, R-M0DN7, R-X3S14): the maintainer decided that shell tabs
  which outlive their agent's terminal stay reachable: the recovery card takes only the main tab's place, where it used
  to replace the whole pane and hide the strip (the triage outcome `recovery-card-strands-live-shell-tabs`). For R-KE5VJ
  this narrows the focus rulebook confirmed on 2026-11-10: the card is home only while the main tab is shown, because a
  usable shell tab must hold focus. The maintainer approved the wording of R-KE5VJ, R-M0DN7 and R-X3S14. Source: triage
  and planning answers for the `tab-closes-ask-and-report` plan.
- 2026-12-24 (R-1DHJ0, R-C34JG): asked whether every message that says something untrue should be corrected, the
  maintainer chose "Fix them all". For an ended Grok Build 2.x session whose saved conversation Farhelm couldn't
  confirm, the reason used to be that the conversation was never captured, although Grok reports its ID at startup and
  only the check of its saved records may have failed. It now says that no saved conversation was found, in the words
  that Restart with… already used. Source: triage outcome `trailing-grok-build-ended-never-captured-wording.md`, plan
  `agents-start-behind-wrappers`.
- 2026-12-24 (R-CYJQ1, R-XDAA9): the promise of a warning about an unsupported filter was removed. It answered an old
  helm that ignored a filter; today's helm applies the list's query or refuses it; source: triage outcome
  `cut-session-list-wording-differs-from-spec.md`.
- 2026-12-26 (R-G6GBH, R-S6QD9, R-ZYMSN): the window shows the open session's activity as read while its automatic mark
  is in flight. New output used to turn the session unread briefly and close its menu. A manual Mark unread leaves the
  pending mark in place because the helm applies the automatic mark first. Otherwise the session could turn unread, read
  and unread again. Source was the maintainer's `TODO.md` entry for plan `sidebar-width-drag-and-read-state`.
- 2026-12-26 (R-AE8SZ, R-XDAA9): keeping the heading's height steady during a Shift+drag retires the accepted gap where
  the range would not return to a row it had already ended on. That kept two ranges from taking turns when the marked
  bar wrapped and moved rows under a still pointer. Source was the maintainer's `TODO.md` entry for plan
  `sidebar-width-drag-and-read-state`.
- 2026-12-27 (R-1DHJ0, R-C34JG) The usual timing advice told users to wait for a report even when Farhelm had skipped
  tracking at launch. Remembering why it skipped tracking lets Restart explain the refusal even if the host's policy has
  since changed. The settled request in `remember-skipped-tracking` covers both the app and agent refusals.

## Deleting sessions

- 2026-09-28 (R-0H21T, R-74JV4, R-CP3RF): confirmed that archiving a checkout never blocks deleting its session, and
  that a Delete which leaves a checkout unarchived is never silent, in the notices bell when Delete or Replace already
  timed out; source: P0203.1, P0203.2, P0203.3
- undated (R-1N89H, R-QV14R): recorded as a maintainer-confirmed decision that partial deletion is accepted without
  rollback, for Delete only and not for removing attachment files during Stop; source: P0612.1
- undated (R-69EG5, R-5ZTSZ, R-NGMQG, R-FKDYP): recorded as a maintainer-confirmed decision that a viewer's state after
  a failed Delete may be either reconnected or detached, with the cleanup failure kept visible and no agent restarted;
  source: P0681.1, P0681.2, P0681.3
- 2026-12-29 (R-5ZTSZ) Plan `session-errors-and-retry` narrows the confirmed visibility rule. The user can dismiss the
  cleanup failure without starting another operation on the session. Reconnecting the viewer still can't hide it.
- 2026-12-12 (R-2PHC8): narrowed the known-gap note on Replace with's pre-create check after `safe-session-replacement`
  made single Replace refuse a visibly mismatched failed run before creating the replacement, while unseen shell tabs
  and changes during creation still leave both sessions running; source: maintainer review of the
  `safe-session-replacement` plan
- 2026-12-29 (R-5ET5A, R-FZD2N) In plan `session-errors-and-retry` the maintainer chose to describe the original (older)
  session and the new one in a partial Replace result and log their full IDs. The same advice has to make sense away
  from the original row, in the Replace with… launcher and the Notifications bell.
- 2026-12-13 (R-0H21T, R-74JV4): narrowed R-0H21T's detail from leaving the folder "where it is" to leaving it behind,
  after a failed move possibly at its journaled archive destination, so that it matches its own summary and R-74JV4;
  this refines the 2026-09-28 confirmation that archiving never blocks Delete without changing what it promises
  (R-4DGJ9); source: triage outcome `trailing-spec-text-product-parts.md`, item 20.
- 2026-12-24 (R-74JV4): the maintainer approved the wording under which a not-archived notice stays in the app's window
  until the user dismisses it or the window's session with its helm is reset, notices from several Deletes are shown
  together, and a later Delete's result never replaces one; source: triage outcome
  `delete-notice-band-drops-left-behind-paths.md` and planning answers for `deletes-finish-or-say-why`.
- 2026-12-24 (R-CP3RF): the maintainer approved that when Delete or Replace already timed out, the notices bell also
  gives the reason it failed or could not be confirmed, not only the checkout it left behind. This extends the
  2026-09-28 confirmation; source: the `deletes-finish-or-say-why` plan (triage outcome
  `late-delete-replace-failure-only-logged.md`).
- 2026-12-26 (R-74JV4, R-CP3RF, R-BBMQG, R-FN8KY): The maintainer asked for every cleanup notice of a Delete or Replace
  to be saved in the notices bell, timely replies included. Until then only a late one or an agent's Delete was saved,
  so dismissing the window's copy, or a reset, lost the leftover path. Dismissing that copy marks the saved one read.
  This extends the confirmations of 2026-09-28 and 2026-12-24. Source: the TODO entry on persisting left-behind checkout
  notices, plan `delete-trash-and-bell-notices`.
- 2026-12-26 (R-V1F7P, R-19PR4, R-1CJK0) The maintainer asked to keep the 20-second notice on a session whose Delete
  carries on in a sandbox or container. Otherwise a session that may still disappear looks untouched. This overrides the
  2026-12-13 decision to settle the slow row quietly in a bulk Delete and extends the 2026-09-07 confirmation of
  R-19PR4. Source is the TODO entry on slow sandbox and container session Deletes and plan
  `delete-trash-and-bell-notices`.
- 2026-12-29 (R-1CJK0) Plan `session-errors-and-retry` lets the user dismiss the 20-second notice that the 2026-12-26
  decision kept on a session whose Delete carries on. Farhelm still never removes it early on its own.

## Restart and resume

- 2026-12-29 (R-ATR1C, R-A4311, R-EXQ3H) In plan `session-errors-and-retry` the maintainer reversed the 2026-12-24
  discard of `pi-omp-restart-lost-on-read-failure.md`. A temporary read error no longer costs Pi or OMP the chance to
  resume. Like Codex and Grok (R-816JY), they keep the offer for another try. A missing file still withdraws the offer
  and now also notifies. A mismatched or invalid target still withdraws it silently.

- 2026-12-26 (R-Q8HQG, R-N3XXK): A connection can drop after the host has restarted the agent. Calling that a failure
  invites another Restart. The maintainer adopted Q2 of
  `product-council/decisions/2026-12-25-launch-answers-tell-the-truth-review.md`: tell the user to check the session
  when the host returns, including after switching away. The helm may already have stopped waiting for an answer.

- 2026-10-03 (R-75ND8, R-3XDE5): the maintainer confirmed that Restart always means the conversation is preserved: when
  Farhelm knows it cannot resume, Restart is unavailable instead of starting fresh or running another command; source:
  P0213.1, P0213.2.
- 2026-11-26 (R-KFY26, R-75ND8, R-8DKG3): the maintainer's decision amended the 2026-10-03 rule that Restart always
  preserves the conversation (R-75ND8): when the transcript file Claude reported does not exist once the old agent has
  stopped, Restart runs the session's start command (Restart with, the replacement's) instead of failing to resume;
  R-8DKG3 states the same outcome from the side of Claude's transcript check; source: P0213.1, P0213.3, P0436.5.
- 2026-12-24 (R-KFY26, R-8DKG3, R-NWSAY, R-75ND8, R-JVJKA, R-XV9Y4, R-NEB0H): the maintainer decided that a Restart that
  has to start fresh says so and names the conversation it dropped. This replaces the silent fresh start of 2026-11-26
  and the 2026-12-08 reading that it tells the user nothing; source: triage outcomes
  `claude-moved-transcript-restarts-fresh.md`, `claude-restart-blank-behind-home-wrapper.md` and
  `claude-remapped-home-restart-starts-fresh.md`.
- 2026-12-24 (R-KFY26, R-JVJKA, R-D91AD, R-8DKG3, R-NWSAY, R-75ND8, R-R4BC1, R-JB9SF, R-G0FD4, R-XT70F, R-MY1TD,
  R-F3C0Y): the maintainer decided that after a finished turn Restart resumes a Claude conversation by its ID without
  looking for its file, so a conversation that Claude has removed ends in Claude's error. This replaces, for that case,
  the 2026-11-26 decision to start fresh instead of failing to resume; source: triage outcomes
  `claude-restart-blank-behind-home-wrapper.md` and `claude-remapped-home-restart-starts-fresh.md`, and the maintainer's
  answer when this plan was made.
- 2026-10-14 (R-BPTZ2, R-Q6EV7, R-J0AV3): confirmed the brief window after a replaced conversation, that a conversation
  never learned long term is a defect, and that resuming a recorded conversation after tracking silently stopped is an
  accepted consequence; source: P0429.1-P0429.3.
- 2026-12-12 (R-BPTZ2, R-BQ832): the maintainer approved stating where the brief window starts for a directly integrated
  agent: at Restart's decision, when it reads the run's conversation and transcript together. A clear that completes
  after it may leave Restart resuming the conversation and transcript it chose, a consistent pair, while a mismatch
  already visible then is still refused. This extends the 2026-10-14 confirmation, with its detailed contracts
  reconciled (R-4DGJ9); source: the maintainer's planning answers for the `clear-and-restart` plan (triage outcome
  `trailing-clear-during-restart`).
- 2026-11-04 (R-GC9N8): confirmed that a conversation learned just before an OS crash or power loss may be forgotten;
  source: P0430.1.
- 2026-10-01 (R-H4XZZ, R-C7SQB, R-K9YVJ, R-7ST9B, R-XAP08, R-JY2D3, R-S249S, R-5JTFV, R-AHMF8, R-TMZS8, R-SMPC8):
  confirmed that Farhelm identifies an agent's conversation only from the harness's own explicit report; identities
  captured by scanning in older builds stay usable (R-SMPC8); source: P0433.3-P0433.5, P0433.7-P0433.13, P0433.15 dated
  stamps.
- 2026-10-01 (R-WZ2W2, R-HR0F4, R-RA2K6): confirmed with the rule that Farhelm identifies an agent's conversation only
  from the harness's own explicit report: Goose named starts and the named Goose Restart with, the Grok hook file and
  Antigravity plugin folder belonging to Farhelm, and a reporting credential not proving Codex's foreground
  conversation; source: P0433.6, P0433.14, P0433.16 dated stamps.
- 2026-10-22 (R-F0MC1, R-8C92G): the maintainer confirmed two accepted exceptions to Restart resuming exactly the
  session's own conversation: a native Goose sub-agent or a nested Goose run inheriting the reporter can replace the
  Resume target, and a child Pi that loads Farhelm's reporter can replace or withdraw it; source: P0443.1, P0443.2.
- undated (R-3VMY2): the old product spec's acceptance scenarios 9 and 10 were folded into R-3VMY2, whose detail states
  their conditions; their own rule IDs were retired; source: P0582.1, P0583.1
- 2026-12-25 (R-H4XZZ): the maintainer decided on 2026-12-24 that a Restart that lands in another conversation is
  refused. The identifier in a directly integrated agent's resume or load answer is therefore no longer an accepted
  report when it names another conversation than the one asked for. This reverses the decision of 2026-12-21 for this
  case and for an agent that speaks another protocol version (R-A6JEC). The maintainer approved the wording. Source:
  triage outcome `restart-adopts-different-conversation-silently.md`, plan `direct-approvals-show-the-action`.
- 2026-12-24 (R-KZ016, R-8Y3CF, R-BPTZ2): the maintainer decided on 2026-12-24 that nothing typed or shown in the chat
  view is lost silently and that a failed restart keeps the old conversation. For a directly integrated agent, Restart
  after a failed one brings the old conversation back, or is refused while that conversation is still there but cannot
  be read, instead of starting empty. The window confirmed on 2026-10-14 and 2026-12-12 (R-BPTZ2) is unchanged; the
  refusal of a mismatch names the saved conversation where nothing will record the other one (R-4DGJ9); source: triage
  outcome `trailing-ambiguous-restart-loses-transcript.md`, plan failed-restart-keeps-conversation, PR 01.

retired: R-VJTJ3

retired: R-M5WZD

- 2026-12-08 (R-S249S): the maintainer decided that after a fresh Claude start whose new run never reports, "no report,
  no Restart" is the preferred behavior but not mandated, and keeping the old capture (each Restart starts fresh again)
  is permitted, settling the open question between P0433.10 and P0213.2 (no report, no Restart) and I0446.6 (keep the
  old capture); the supervisor keeps the old capture, which stays allowed; source: maintainer decision 2026-12-08
- 2026-12-08 (R-S249S, R-3XDE5): the preferred behavior was simple enough to adopt, as the maintainer allowed: a fresh
  Claude start clears the old capture (R-XV9Y4), so its new run offers no Restart until it reports, and the permitted
  kept capture is gone from both rules; source: maintainer decision 2026-12-08
- 2026-12-08 (R-THAT6, R-8885F): decided that in Restart with and Replace with, search results and recent setups that
  set a held field show disabled even when they name the current value, and a pick that still reaches one is refused
  with the reason, settling the open question between P0214.4 (shown disabled) and P0217.2 (refused) as one behavior
  worded twice; source: resolved on the maintainer's behalf 2026-12-08, at their request, as a question needing no
  product judgment
- 2026-12-08 (R-NWSAY, R-KFY26): confirmed the reading of P0442.10 the migration left pending (ledger conflict C35):
  "Resume is never silently turned into fresh" covers a conversation that still exists, and the maintainer's 2026-11-26
  missing-Claude-transcript fresh start, which tells the user nothing, is the one case in which Restart starts fresh;
  source: resolved on the maintainer's behalf 2026-12-08, at their request, as a question needing no product judgment
- 2026-12-08 (R-4JAN2, R-H4XZZ, R-A01NM, R-TK73X): the maintainer approved conversation identity for directly integrated
  harnesses: the session identifier the agent's protocol reports is admitted as the accepted report beside hook, plugin
  and extension reports (R-H4XZZ was confirmed 2026-10-01 for those channels only), the vendor discriminator is scoped
  to the external channels, and a Restart keeps the old transcript above a separator when the protocol resumes, or
  replaces it with the agent's own replay when it loads; source: maintainer decision 2026-12-08, on the planning
  questions page of the `directly-integrated-harnesses-acp` plan
- 2026-12-10 (R-C34JG, R-1DHJ0): decided that a directly integrated agent's refusal of Restart states no timing and
  names the conversation the session kept instead, and that the app's reason says Farhelm has no conversation it can
  resume for the session, points to Restart with… in the Restart menu and still invites feedback, since its "not
  captured" offer can stand for a run whose agent can continue no conversation, where the timing never comes true; the
  agent instructions keep the timing; source: answered on the maintainer's behalf 2026-12-10 by the plans landing
  monitor, on a block of the `directly-integrated-harnesses-acp` plan
- 2026-12-13 (R-75ND8, R-WB6GW): the maintainer approved adding R-WB6GW, the accepted 2026-12-08 gap that Codex
  conversations started through MCP or from an unknown source are not followed, to the tracking gaps under which Restart
  may resume an earlier conversation or none, reconciling the 2026-10-03 decision that Restart always preserves the
  conversation with it (R-4DGJ9); source: the maintainer's planning answers of 2026-12-13 for the `spec-text-accuracy`
  plan (triage outcome `trailing-spec-text-product-parts.md`).
- 2026-12-14 (R-TK73X): spelled out what follows a directly integrated agent's load replay: the new run's own warnings
  from before the replay (those naming the prompts the previous run still had waiting, or input lost while Farhelm
  recovered the run) show again after it, ahead of anything the new run sends, and a previous run that left no
  transcript but had prompts waiting carries only those warnings, with no separator above them. The approved behavior,
  the replay taking the carried transcript's place, is unchanged; source: PR 02 of the `acp-supervisor-prompt-queue`
  plan.
- 2026-12-24 (R-TK73X): the maintainer decided that a Restart that interrupts a `session/load` replay carries the whole
  transcript the replay was replacing, with the interrupted run's warnings below the new separator ("Close them all", on
  the remaining ways something of the user's is lost). It used to carry the partial replay, so when the next load failed
  too, the earlier history was gone. Carrying both was the alternative; it repeats messages. Source: triage outcome
  `restart-during-load-drops-set-aside-history.md`, plan `direct-history-survives-restart`.
- 2026-12-24 (R-TK73X, R-BPTZ2): The maintainer approved keeping a prompt the clear still holds at close as one the
  agent didn't get. Losing it was the reason to refuse Restart on 2026-12-13 (`trailing-clear-restart-held-prompts.md`).
  This replaces that refusal and the 2026-12-14 choice to carry only warnings when there is no transcript. Even when
  Restart takes the transcript it selected earlier, what needs recovering is determined at close. Consent to stop a
  working agent and the window confirmed on 2026-12-12 stay as they were. See plan `keep-typed-messages` and triage
  outcomes `restart-unwritten-prompt-unnamed.md`, `trailing-rehydrate-failed-discards-recovery-warnings.md`,
  `trailing-restart-fallback-stale-queued-warnings.md`, `trailing-reopened-runtime-lost-prompt-unwarned.md` and
  `closed-run-carry-test-never-closes.md`.
- 2026-12-24 (R-6HGQG, R-Q6EV7, R-75ND8, R-3XDE5): asked what to do with a report that nothing ties to its launch once
  the session's terminal is gone, the maintainer decided "Discard it, and name this as an accepted gap". Such reports
  used to wait for good, and kept Replace of several sessions refusing the session. Source: planning question of
  `agents-start-behind-wrappers`, triage outcome `trailing-stale-report-file-terminal-less-spin-loop.md`.
- 2026-12-24 (R-BPTZ2): the maintainer accepted, for agents in a terminal too, that a conversation change during Restart
  can make it refuse after the agent was stopped; source: triage outcome `restart-races-conversation-switch.md`.
- 2026-12-24 (R-AZTQ6, R-75ND8, R-3XDE5, R-Q6EV7): the maintainer accepted that a Grok conversation started or loaded
  after the clock was set back is ignored. The old root spec said that competing selections fail closed without "a
  general event log or clock-recovery protocol" (until commit `b14f3355c`), and the rule had lost it; source: triage
  outcome `grok-clock-step-back-keeps-old-conversation.md`.
- 2027-01-01 (R-YA6QK, R-75ND8, R-3XDE5, R-Q6EV7): Grok Build 2.0.31 stopped reporting `/new` when it happens, so
  Restart keeps offering the conversation the user left until Grok reports another. The maintainer accepted that
  ("Accept it for now", "this is fine"). Asked separately, they also accepted that an empty conversation Grok reports as
  it quits makes Restart unavailable ("Yes, that's fine too").

- 2026-12-26 (R-BPTZ2, R-C34JG, R-1DHJ0): the TODO entry "Refuse plain chat Restart and ended-launch mismatches with
  both conversation IDs for \"Restart with…\"" changes two decisions. Naming only the saved conversation (2026-12-24,
  R-KZ016, R-8Y3CF, R-BPTZ2) leaves the user no way to pick the other one from the refusal. When Farhelm can't count on
  recording it, the refusal gives both IDs if it could record the other one. With nothing saved the app disables
  Restart, so the user never sees that refusal. The explanation agreed on 2026-12-10 now gives the unsaved ID there too
  once the agent host is gone. A failed attempt to open one by ID leaves the same choice to make on the next Restart.
  Source: plan `chat-restart-and-helper-cleanup`, `pf-010`.
- 2026-12-26 (R-BPTZ2): The maintainer narrowed the accepted window for terminal agents at planning. While Farhelm
  retries a failed read of a conversation report for up to one minute, an unnamed Restart refuses before stopping the
  agent. The report could name a different conversation from the saved one. Naming the conversation in Restart with…
  still works. Source: plan `restart-and-teardown-follow-ups`.

## Launch templates

- 2026-10-10 (R-MHSFN, R-GAE06): the maintainer confirmed that a template's session name, launch command and resume
  command cannot contain control or invisible formatting characters, refused from the GUI, the CLI or an agent alike,
  with a template saved earlier still launching but refusing any saved change until fixed; source: P0054.1, P0054.2
- 2026-10-11 (R-MHSFN): that rule was extended; the old product spec does not say what the extension added; source:
  P0054.1
- 2026-10-21 (R-TSDZ2): the maintainer confirmed one exception to the rule that a GUI write never undoes an agent's or
  the command line's change: GUI saves of launch templates and of number-key bindings stay last-write-wins, with the
  overwrites that causes accepted; source: P0663.1, I0148.3
- undated (R-MVFNJ): the template list's missing-name error for a chosen template deleted while the list is open was
  described as matching the retired webview app; source: P0420.6
- 2026-12-08 (R-ESBSE): decided that when a template applied by shortcut removes the launcher's focused control, focus
  returns to the launcher's search, settling the open question between P0130.4 and I0860.5; the code still moves focus
  to the closest remaining launcher control; source: resolved on the maintainer's behalf 2026-12-08, at their request,
  as a question needing no product judgment
- 2026-12-08 (R-CST41): decided that the sequence pill keeps its place, centered on the main area and 9 pixels lower in
  the Mac window while a session is open, settling the open question between P0132.12 and I0861.7; source: resolved on
  the maintainer's behalf 2026-12-08, at their request, as a question needing no product judgment
- 2026-12-08 (R-CST41): decided that the sequence pill fades in over 200 ms at full size without scaling, settling the
  open question between P0132.12 (fade and scale) and I0172.2, I0861.9; source: resolved on the maintainer's behalf
  2026-12-08, at their request, as a question needing no product judgment
- 2026-12-08 (R-RJXBB): decided that the sequence pill's candidates follow the app's current template list live,
  settling the open question between P0132.13 (a catalog read when the prefix starts) and I0861.8; source: resolved on
  the maintainer's behalf 2026-12-08, at their request, as a question needing no product judgment
- 2026-12-13 (R-Q8HQG, R-EZ7S8, R-5Q8F9): the maintainer approved three launcher rules matching what the app does. A
  quick launch refused while applying a template shows the plain warning line (R-EZ7S8, R-XENXN) rather than the
  bordered alert R-Q8HQG had promised for every refused launch. Picking a template in the quick switcher opens New on
  its default prefill at once and applies the template when the catalog read finishes; the rule had promised a
  cancellable loading state that was never built, and its absence is now an accepted gap; source: the maintainer's
  planning answers of 2026-12-13 for the `spec-text-accuracy` plan (triage outcome
  `trailing-spec-text-product-parts.md`).
- 2026-12-13 (R-FFS9P): widened in place, rather than with a companion rule, so that its escaping and remove-then-add
  reset name every template editor text field, and the Custom approvals flags box started escaping. The migration had
  carried those sentences out of one long editor paragraph of the old product spec into the initial prompt's rule, while
  the editor escaped every other text field too; its enforcing test covered the command and the model. The planning
  question said the editor already escaped every field, custom flags included, but the flags box drew stored words as
  typed. An agent can write a template's custom flags through the helm, and R-07RYQ wants host text escaped wherever it
  appears, so the box now shows such words escaped and read-only until Approvals is removed and added again. A custom
  agent's model and effort follow a one-word grammar, so saving refuses such characters there, and the effort box
  refuses them without escaping them; source: the maintainer's planning answers of 2026-12-13 for the
  `docs-and-comment-cleanup` plan, and the landing monitor's answer on the maintainer's behalf to that plan's second
  block the same day (triage outcome `trailing-citation-rewrite-misattributions.md`).
- 2026-12-24 (R-FFS9P, R-C4JRZ, R-MHSFN): the maintainer decided that a field the user is editing stays editable when it
  holds hidden characters and shows each one as a code at once; only a loaded value nobody has touched is locked. For
  edited text this replaces the read-only treatment confirmed on 2026-12-13. Until then one pasted joined emoji made a
  first message read-only, and a character pasted into a template field stayed invisible until the template was opened
  again. R-MHSFN lost its reason, "the template editor's single-line fields can neither show nor keep them", which is no
  longer true; what a save refuses did not change. The planner applied the decision to every text field of the editor
  but a custom agent's effort, and left the launcher's wrapper prefix locked; source: triage outcomes
  `pasted-line-endings-lock-prompt.md` and `trailing-template-editor-paste-leaves-hidden-chars-unescaped.md`, planned in
  `direct-composer-keys`.
- 2026-12-13 (R-P2C21): the maintainer approved, word for word, saying that Clone and Replace with of a retired agent
  (such as Cursor or old Grok) show its saved Custom words read-only in the saved-launch summary and keep the launch
  refused until the user switches to an offered agent or to Command; switching to an offered agent clears them. Until
  then the rule promised those words were editable in Clone and Replace with without exception, while the launcher
  deliberately shows a retired agent's saved launch read-only; source: the maintainer's planning answers of 2026-12-13
  for the `retired-cursor-polish` plan (triage outcome `trailing-cursor-custom-edit-rule.md`). At that plan's landing
  the same day, its agent-type clearing was scoped to launcher drafts so that it agrees with R-8RFZD's approved
  Templates editor wording; this changed no behavior.
- 2026-12-13 (R-8RFZD): the maintainer approved, word for word, scoping the clearing of choices and of a permission
  equal to the previous agent's default to switching agents in a launcher draft. The Templates editor keeps every saved
  row as an explicit field until the user changes or removes it, and `farhelm agent template edit` preserves the fields
  it is not given, so a template repaired from a retired agent keeps an explicit YOLO visible in the editor and on the
  approval card. Until then the rule did not say which surface it governed; source: the maintainer's planning answers of
  2026-12-13 for the `retired-cursor-polish` plan (triage outcome `trailing-cursor-repair-permissions.md`).
- 2026-12-13 (R-P2C21): the maintainer approved scoping the clearing of Custom and its words on an agent-type change to
  the launcher. The Templates editor had always kept them across an agent switch, as it keeps every other field, so a
  Custom-to-Custom switch (a retired Cursor or old Grok template repaired to another agent included) carried the old
  agent's words into the saved template. The rule now says so: the editor keeps them visible for review before Save and
  refuses Save when the new agent type offers no Custom (R-BKGDB). Clearing them in the editor was the rejected
  alternative; source: triage outcome `trailing-template-switch-custom-flags.md`, planned in the
  `launcher-and-template-fixes` plan.
- 2026-12-24 (R-FFS9P): a repository holding invisible formatting no longer keeps its raw value through an unrelated
  save, because the editor now refuses to save a repository that does not parse (R-6BFEX). Source: triage outcome
  `template-editor-saves-invalid-repository.md`.
- 2026-12-24 (R-43XN2, R-9E7MH): the maintainer decided that a container host's templates are disabled when a new
  machine is accepted for it ("Disable such templates when a new machine is accepted"). The rule used to name only
  missing recipes and places as inapplicable, and did not say what happens to a template whose host entry became another
  machine. Recent container setups and the remembered container host already fell under R-505C2 and now follow it;
  source: triage outcome `container-template-follows-host-to-new-machine.md`
- 2026-12-24 (R-G1759, R-F39RC): the maintainer decided that Farhelm refuses to save what can never work, so new and
  renamed template names also refuse `/` and `\`. Until then the app could neither save nor delete such a template.
  Stored names holding them stay usable. Source: triage outcome `template-name-with-slash-stuck.md`.
- 2026-12-24 (R-22S0V): the maintainer approved extending it to a prefix held after it cut the selection in a launcher
  field, which used to start a sequence. Source: triage outcome `held-cut-key-starts-template-sequence.md`, with the
  wording approved during planning of `template-editor-refuses-bad-values`.
- 2026-12-24 (R-2456G, R-5RZZ4): the maintainer decided that templates applied together are judged for the permission
  banner also when they end on the agent they began with, and also when an earlier one of them chose the more dangerous
  permission itself; source: triage outcome `stacked-templates-raise-permission-unwarned.md` and the maintainer's answer
  while it was planned.
- 2026-12-26 (R-2456G, R-5RZZ4): the maintainer confirmed that a template's reset to a more dangerous default warrants
  the red banner and Undo even without an agent switch. Only naming the final mode counts as choosing it directly.
  Source: plan `launcher-and-template-form-polish`.
- 2026-12-27 (R-5RZZ4, R-2456G, R-KP0KP, R-W7W3F) In plan `surface-sequence-choice-loss` the maintainer confirmed that a
  direct sequence ending on an agent compares the final automatic permission with every earlier effective agent mode,
  including defaults of selected agents. A shell contributes no mode. Even an explicit YOLO before the last switch or
  default reset can leave a loss of Guarded to warn about. Name the most recent safer mode and wait for a fresh Launch
  in New even if the sequence is complete. The TODO also called for showing dropped choices on unseen launches.
- 2026-12-24 (R-NRR41, R-RJXBB): a template name completed with Tab matches only exactly at Enter and is refused when it
  is gone. Until then it was matched again like a typed word, on purpose, so it could start a longer-named template;
  source: triage outcome `completed-name-launches-longer-named-template.md`.
- 2026-12-26 (R-V8RAK, R-2AMC4, R-FFS9P): the editor and Save as template could save a model only another agent offered,
  a model with whitespace in it or a relative folder. Every use could then fail. The app now checks those values on
  save, trimming the model first. A template can still leave the agent type open, and the catalog still leaves room for
  custom model IDs. The maintainer approved these checks in the `template-validation-and-stacking` plan.
- 2026-12-26 (R-W310D): outer spaces on a stored model ID enable Save on opening so the user can repair it. Leaving an
  untouched template asks nothing. Typing outer spaces on a clean ID asks nothing either, since Save would trim them
  away. Source is the `template-validation-and-stacking` plan.
- 2026-12-26 (R-NNAQK): the `template-validation-and-stacking` plan calls the shared save check the store's shape check
  to distinguish it from the new shared value check. The guarantee the maintainer approved on 2026-12-24 stands. Only
  the check that Undo itself must pass decides between Delete and Delete permanently.
- 2026-12-26 (R-V8RAK, R-D3VJ6, R-8RFZD, R-P2C21, R-NNAQK): the `template-validation-and-stacking` plan extended the
  app's value checks to agent writes. A change of agent type could leave the template with settings the new agent would
  refuse every time, including Custom permission flags. The helm names all the problems before asking for approval so
  the agent can fix or explicitly clear those fields in one edit. As with the editor, these checks have no bearing on
  Undo.
- 2026-12-26 (R-TSDZ2, R-ERVXQ, R-EAS4J): a template rename became one helm transaction that writes the new name, moves
  the ⚡ mark and number key, and deletes the old name. Until then the app saved the new name, moved the mark and key
  and deleted the old name in separate writes, so a failure partway left both templates. The last-write-wins exception
  the maintainer confirmed on 2026-10-21 stands for field edits and number-key writes. A rename refuses to overwrite
  another template. The agent-write rule stopped calling itself the only exception to last-write-wins. What an agent's
  approval covers did not change. Source: the maintainer's TODO entry from plan `templates-apply-what-they-show`, plan
  `atomic-template-rename`.

## Settings and shared preferences

- 2026-10-22 (R-ZAXXN, R-9VCZC): the maintainer decided the default for a failed GUI save: report it, discard the
  attempted change, start the next view or save from what the helm reports, and never retry or replay it automatically;
  source: P0664.1, P0664.2
- 2026-11-13 (R-4CR8M): the maintainer decided that appearance is a helm preference rather than a per-device one; on the
  move, the old app's per-device choice was not carried over, so everyone starts at System; source: P0268.2, P0268.3
- 2026-11-13 (R-HMEQP): the maintainer decided that the sidebar width is a helm preference shared by every client; on
  the move to the desktop app, the sidebar width starts at the default: the desktop app carries over no width an earlier
  app remembered; source: P0269.3, P0269.4
- 2026-11-13 (R-XJ4F9): decided that the sound switches are helm preferences shared by every client rather than
  per-device ones; source: P0305.3, P0268.46
- 2026-12-13 (R-56SP9, R-T2QB1, R-NR1D5): the maintainer approved extending R-56SP9 so that an open inline Delete
  confirmation or a pending Delete in Settings' Tensorlake or Containers leftover lists also keeps Settings open when a
  closing save finishes, so the confirmation is not dismissed unanswered and a failed Delete's reason stays visible; a
  form's own footer Delete confirmation stays excluded (R-T2QB1), and an ordinary Escape or Close still does not wait
  for leftover cleanup (R-NR1D5); source: the maintainer's planning answers of 2026-12-13 for the
  `settings-dialogs-and-focus` plan (triage outcome `trailing-close-save-closes-over-inline-delete-question.md`).
- 2026-12-14 (R-EJJ1R): reconciled with the confirmed configuration import (R-D49ES): an explicit, confirmed import
  replaces all portable configuration, changes an agent or the command line made included, so it joins the exceptions to
  GUI writes never undoing such changes; source: the `config-export-import` plan's spec compliance list
- 2026-12-19 (R-JTDBW): the maintainer confirmed in the `notifications-waiting-copy` plan that Settings search skips
  dynamically listed built-in agent names outside Agents so those lists can't outrank an agent's own page. The waiting
  switch takes its synonyms (`questions`, `approvals`, `folder-trust`, `prompts`) from the built-ins'
  `WaitingAlertSupport`.
- 2026-12-22 (R-5YFKT): the maintainer confirmed that both export opt-ins, credentials and SSH host tunnels, are locked
  while the Save panel is open or an export is out. They used to stay enabled on purpose, with a change applying to the
  next export. On macOS the Save panel leaves Settings usable, so unchecking credentials there hid the "Not encrypted."
  banner while Save still wrote every saved credential in the clear. The `config-export-lock-opt-in-checkboxes` plan
  extended the lock to an import's Open panel, inspection and import, since the page does one thing at a time. Source:
  triage outcome `trailing-config-export-uncheck-creds-while-save-open.md`, Q8.
- 2026-12-23 (R-9BKQW, R-HMS9P, R-3TSBX): asked how the launcher should help with a missing checkout folder, the
  maintainer chose buttons that open Settings or Host settings at the control a message names, for the ten messages the
  planning page listed rather than for every message that names a setting, and kept the launcher's inline Default
  checkout folder field as it is. The maintainer then took one of the ten out: the notice about a late Always allow
  answer, above the approval cards, gets no button. Where a custom agent's lost resumption greys Restart with…, the
  Restart menu gets an entry that opens the setting, since a menu entry cannot hold a button. Source: the maintainer's
  planning answers for the `settings-links-at-control` plan.
- 2026-12-23 (R-2743Q): the maintainer agreed with the product council that a click on a switch that saves at once is
  ignored when the switch changed by itself after the button went down, for every such switch in Settings and in a
  host's settings. Until then letting go asked for the opposite of the new value, so it could grant a permission the
  user was removing. Source: `product-council/decisions/2026-12-23-switch-changes-while-pressed.md` and triage outcome
  `trailing-permission-switch-held-press-flips.md`, executed by the `questions-need-a-fresh-click` plan.
- 2026-12-24 (R-RW2E7, R-4PAGG, R-YNKQ8, R-2805S): the maintainer decided that deleting a saved credential asks first
  ("Deleting a credential asks, like deleting a recipe does", "Ask in place, starting on Cancel"), whether or not
  session confirmations are skipped. Before, the editor's Delete, which sits beside Cancel and Save, removed the only
  copy Farhelm had of a secret on one click, as the web app's editor did. This adds saved credentials to the deletions
  that start on Cancel, which the 2026-12-13 R-YNKQ8, R-4PAGG entry extended to disposable sandbox and container hosts;
  that entry stands. Source: triage outcome `credential-delete-asks-nothing.md`, executed by plan
  `always-ask-before-hidden-loss`.
- 2026-12-24 (R-GP73S, R-9BKQW): the maintainer decided that a failure is reported where the user is looking, or in a
  notice if they moved on, so a "don't ask again" for host setup or removal that could not be saved is reported in a
  notice while Hosts is closed. The maintainer also approved a button to the setting on that notice, which adds one
  message to the list settled on 2026-12-23, because it has the same shape as the failed What's new opt-out; source: the
  triage outcome for `refused-host-setup-silent-from-rail` and the approval of R-9BKQW's wording for the
  `host-setup-questions-hold` plan.
- 2026-12-24 (R-NS0X3, R-H6N07): the maintainer accepted that closing Settings while a recipe's Delete is out doesn't
  ask about that recipe's unsaved edits, which are gone if the Delete then fails, because the user has just agreed to
  delete the whole recipe. The app already did this on purpose, but these rules didn't say it. Source: triage outcome
  `close-during-recipe-delete-drops-edits.md`, plan `rules-terminal-and-agents`.
- 2026-12-24 (R-MX3GK, R-P8E54): both rules described an unsaved choice that was already in use elsewhere and was taken
  back when its save failed. The app has no such copy: only the control the user changed shows the choice before it is
  saved. The maintainer decided to correct the rules; source: triage outcome `unsaved-setting-rules-disagree.md`.

- 2026-12-26 (R-9BKQW, R-X0YPF): the maintainer chose to carry the required custom agent ID from Restart with… into Add
  custom agent, leaving resumption unchecked. The permanent help beside the switch explains which sessions need it,
  since Command tab sessions have their own resume command. Source is the `launcher-focus-and-custom-id` plan.

- 2026-12-27 (R-MBG7X, R-75NAZ, R-NS0X3): a refusal during a closing Save used to take the user back to the failed form
  even if they had started typing elsewhere. The same rule now applies to every reason the close stops. Show the page if
  the user waited. Otherwise explain the problem in place, since search can hide even the marked row. A refusal that
  left no draft can still stop the next close. Source is plan `stay-put-on-close-save`.

- 2026-12-27 (R-C4076, R-V8TGG, R-NS0X3, R-MBG7X, R-2805S) A typo could cost the user an entire post-clone script.
  Keeping the draft while silently updating its comparison base would let the next Save overwrite a command-line edit.
  The user now sees both values and chooses whether to keep the draft against the new base. Even a validation error
  calls for that check because the helm validates before it compares. A reload can match the draft while the close
  question is open, so its Discard and Save check for the unseen refusal again. Source is plan
  `retain-refused-checkout-edits`.

- 2026-12-28 (R-5YFKT, R-818J3, R-NR1D5, R-NS0X3, R-MBG7X) The maintainer asked for both transfers to be modal from the
  file picker on. A terminal failure stays up for acknowledgement, so closing no longer has to find an unseen export
  failure. A refused Save whose reload matches the draft can still leave an unseen failure. Source is plan
  `modal-configuration-transfers`.

- 2026-12-28 (R-818J3) The maintainer decided that an import waits until a recipe Delete has been answered. Until then
  only the helm's inspection looked for a running Delete. It can't see one still waiting behind other requests, which
  could then delete an imported recipe of the same name. Recipe builds still don't refuse the press. Source is triage
  outcome `trailing-import-overtakes-recipe-deletion.md`, plan `import-waits-for-recipe-delete`.

## Desktop app chrome

- 2026-11-13 (R-NHE74): the maintainer decided that the desktop app's open-source notices live in an Open-Source Notices
  window opened from the Mac app menu, showing the command line's notices plus the embedded fonts' license; source:
  P0414.1, I0190.3.
- 2026-12-24 (R-NHE74): the maintainer approved the wording that the window also shows the MIT notices of the OpenCode,
  OMP and Muse marks. Until then those notices were only in the source repository; source: triage outcome
  `harness-marks-ship-without-licenses.md`, plan `app-starts-and-explains`.
- 2026-12-24 (R-ZF97Y, R-8DCBW): the maintainer decided that the title bar Farhelm draws on Linux, where the compositor
  draws none, is written into the rules. Until then R-ZF97Y read as if it forbade the bar. The coordinator of the move
  to the current GUI had settled the bar itself on 2026-11-13 and 2026-11-14; no approval by the maintainer from that
  time is known; source: triage outcome `linux-title-bar-missing-from-spec.md`, plan `rules-hosts-and-app`.
- 2026-12-24 (R-PQG7D, R-81K6B): the maintainer accepted that a window closed maximized reopens maximized also on a
  display its old frame does not fit, with the safe size behind it. The rule had promised the safe size alone; source:
  triage outcome `unfitting-frame-reopens-maximized.md`, plan `rules-hosts-and-app`.
- 2026-12-29 (R-PQG7D, R-81K6B): a window just past an edge lost its size on every launch. Plan
  `mac-second-display-restore` keeps a fitting size centered, including behind a maximized window. This replaces the
  safe size in the 2026-12-24 decision for that case. On macOS the window returns to its last display when connected.
- 2026-12-26 (R-3WZ1J, R-CG77E, R-HMEQP): the sidebar narrows temporarily in a window where the saved width would clip
  the session pane. The saved width returns when there is room. Source was the maintainer's `TODO.md` entry for plan
  `sidebar-width-drag-and-read-state`.
- undated (R-KGYTX): a second Linux launch that cannot reach the open app refuses at the app lock "as before": the
  refusal predates the hand-off that brings the open app's window forward; source: P0017.1.
- undated (R-7WYCK): the hover-text timing rule was written for "the web and desktop clients"; the web client is gone,
  so the rule now names only the desktop app; source: P0295.1.

## Terminal

- 2026-08-19 (R-69Y1W): ESC CR verified as the newline binding Claude Code and Codex honor in place of submit, so
  Shift+Enter inserts a newline in both (a vendor observation); source: P0346.3
- 2026-09-28 (R-6GBV1, R-EQ4P1, R-X38E6): the maintainer confirmed that the process keeping a terminal and its socket
  are an implementation detail, not an interface; the rule was confirmed for the private tmux server earlier releases
  used and carried over to terminal hosts; source: P0678.1, P0678.5
- 2026-10-02 (R-Y5AV7): accepted that the Linux text size chord takes over Ctrl+Shift+− (Ctrl+_) inside the terminal;
  source: P0347.5
- 2026-11-04 (R-MJMRJ): accepted that extreme cumulative resizes on a quiet terminal can exhaust its recovery journal
  without a save, as the one exception to the flow-control guarantees; source: P0356.3
- 2026-11-13 (R-174A5): decided that Cmd/Ctrl with = or − and no Shift are not app shortcuts and there is no interface
  zoom; source: P0347.4
- 2026-11-13 (R-0VDWM): the maintainer decided that terminal text size is a helm preference rather than a per-device
  one; source: P0347.7
- 2026-11-15 (R-PG5C8): decided to accept the race in which a just-displaced window's reconnect briefly takes a terminal
  from the new seat holder; source: P0360.2
- 2026-11-21 (R-PT2FR, R-GC548): decided that terminal fidelity targets what common agent CLIs and shells use, with the
  listed rare xterm divergences accepted, and that the cursor keeps the theme's color when a program sets its own;
  source: P0343.1, P0343.2
- 2026-12-08 (R-W9PAV): the maintainer decided that a user's tab Close that fails while the shell still runs is reported
  and left to the user to retry, with no automatic retry, writing down the behavior the code already had; source:
  maintainer decision 2026-12-08
- 2026-12-08 (R-XSEK7, R-6GBV1, R-EQ4P1, R-X38E6): the maintainer approved that a directly integrated agent runs in an
  agent host rather than a terminal host, under the same stance that the host and its socket are an implementation
  detail, not an interface, which until then named terminal hosts only; source: maintainer decision 2026-12-08, on the
  planning questions page of the `directly-integrated-harnesses-acp` plan
- 2026-12-08 (R-G77EW, R-E29QB, R-869QJ, R-K1MAG): the maintainer approved scoping the real-TUI, no-composer and
  Shift+Enter rules to raw PTY terminals and shell tabs, with an experimental directly integrated agent's main tab
  showing Farhelm's direct-agent surface and its local prompt editor (where Shift+Enter breaks the line) beside ordinary
  shell tabs; source: maintainer decision 2026-12-08, on the planning questions page of the
  `directly-integrated-harnesses-acp` plan
- 2026-12-08 (R-VSRPH, R-MMYJW): the maintainer approved scoping Settings' web link choice to PTY terminals, with a
  directly integrated agent's transcript opening its web links on click always, subject to hover disclosure and mismatch
  warnings; source: maintainer decision 2026-12-08, on the planning questions page of the
  `directly-integrated-harnesses-acp` plan
- 2026-12-12 (R-47Y29, R-MMYJW, R-6D18Q): the maintainer approved stating the Mac app's loopback known-destination
  refusal (R-SZ05K) in the product rules and pointing R-MMYJW and R-6D18Q at it, clarifying that a loopback URL is local
  only when the session itself runs on this Mac rather than merely looking local from a remote host's perspective;
  source: maintainer review of the `link-and-tunnel-consent` plan
- 2026-12-09 (R-869QJ): dropped "and Enter sends" from R-869QJ's detail, which went past the approved Shift+Enter
  scoping; that Enter sends from a directly integrated agent's prompt editor is the GUI direct-agent module's own rule;
  source: maintainer decision 2026-12-08, approval 3 on the planning questions page of the
  `directly-integrated-harnesses-acp` plan
- 2026-12-10 (R-Q52B9, R-7V91N, R-WQ1JJ): added R-Q52B9, that a directly integrated agent's transcript and prompt editor
  follow the terminal text size and that its surface counts as an open terminal for the text size shortcut, and pointed
  R-7V91N and R-WQ1JJ at it, so neither reads as complete without the exception; before it, both rules spoke only of
  terminals and the desktop app's module rule read "terminal text" to include the transcript; source: answered on the
  maintainer's behalf 2026-12-10 by the plans landing monitor, on a block of the `directly-integrated-harnesses-acp`
  plan
- 2026-12-21 (R-Q52B9): `direct-agent-turn-layout` sets times, stats, quiet notices and the status line one point below
  terminal text, down to the same minimum. Pinned warnings, approval wait and key lines and voice controls keep their
  size so a large text setting still leaves room for the draft.
- 2026-12-19 (R-BTRYC, R-7ED6A, R-WESKB): the maintainer confirmed that the underline, warning and click follow the
  whole wrapped link. A change on another row can invalidate a press and change a warning under a resting pointer.
  Beyond the label budget only the hovered stretch underlines, keeping the incomplete warning and full destination.
  Source: planning answers for `wrapped-link-underline`.

- 2026-12-19 (R-4F29C, R-6KVKF): the maintainer confirmed joining anonymous links to the same target across edge-to-edge
  breaks and indented wraps with a four-column margin. This covers programs that repaint each line separately. A host
  split over such a break can still read as the destination, as with a single hyperlink. Source: planning answers for
  `wrapped-link-underline`.

- 2026-12-20 (R-E29QB): reconciled the no-send-button rule with the agreed toggle-to-talk control (R-4DGJ9). Send on the
  transient voice pill finishes recording and uploads it; the voice delivery rule (R-D30DP) decides whether the preamble
  and path are typed into the terminal. The program still owns the input line.

- 2026-12-21 (R-174A5): aligned terminal pass-through with the user-configured shortcut exception in R-Y35VV. There is
  still no interface zoom or default binding for these keys.

- 2026-12-24 (R-W9PAV): the maintainer decided that a refused tab close whose tab is no longer listed shows its reason
  somewhere that outlives the tab, leaving out the harmless answer that the tab was already gone (the triage outcome
  `unconfirmed-tab-close-error-dropped`), and approved the rule's text. The outcome left open where; the plan chose a
  window notice rather than the session's own failure line, which the next failure overwrites, and to count only a tab
  that goes within a few seconds of its refusal, so that a refusal the user has read does not come back when the tab
  later goes for a reason of its own. The sentence on a refusal that a reset kept from arriving was added while
  building, to say what R-2N7QS already requires. So was the clause that the strip shows a harmless refusal while it
  still lists the tab, where the approved text said only that such a refusal is not reported. Source: triage and
  planning answers for the `tab-closes-ask-and-report` plan.
- 2026-12-26 (R-W9PAV, R-Z6GFB): Past the 20-second reply bound, the place that outlives the tab (2026-12-24) is the
  Notifications bell. The maintainer confirmed that a close that finds the tab already gone still adds nothing and a tab
  that opens late leaves selection and focus alone. See plan `late-action-bell-notifications`, the TODO "Report late
  failures and unconfirmed outcomes of Stop, Restart, Rename, and session creation in the Notifications bell." See also
  the council's recommendation in `product-council/decisions/2026-12-25-deletes-finish-or-say-why-review.md`,
  question 2.
- 2026-12-24 (R-PT2FR): the maintainer added four cases to the closed list of accepted terminal differences that they
  had confirmed on 2026-11-21, so that they aren't reported again: a clipboard request that names several targets,
  writing over a half-erased wide character, cutting a wide character at the right edge, and insert mode with one there.
  Asked which reported terminal faults to fix, they chose all but the four that need a rare mode or a half-erased wide
  character. A wide character drawn over a half-erased or cut one stays blank until the program erases there first, so
  the rule says that, where the approved wording said that a redraw brings it back. Source: triage outcomes
  `clipboard-write-naming-two-selections-lost.md`, `wide-character-over-erased-half-vanishes.md`,
  `cut-wide-character-blanks-left-neighbor.md` and `insert-mode-blanks-character-before-cursor.md`, plan
  `rules-terminal-and-agents`.
- 2026-12-24 (R-6KVKF): the maintainer decided, in the words "Go with the council.", to stop collecting disguises that
  the link warning misses and honest links it warns about. The council had advised dropping the reported ones and adding
  one sentence to the rule, so that they stop coming back. The plan limited this to the warning: the address shown on
  hover must still be right, and reports that it is wrong stay welcome. Source: triage outcome
  `dot-lookalikes-missing-from-table.md`, plan `rules-terminal-and-agents`.

## Attachments, file links and downloads

- 2026-10-10 (R-ZG8YS): confirmed that the attachment failure guarantee covers Farhelm's own failures and crashes, and
  that an attachment surviving a power loss or system crash right after its upload is best effort; source: P0374.1
- 2026-10-17 (R-7NSYZ): confirmed that file disclosures and transfer messages need not render names differing only by
  leading or trailing spaces, other Unicode spaces or lookalike letters differently; source: P0365.13
- 2026-10-18 (R-TYWK4, R-E25N5): confirmed that a plain click on a terminal file path only downloads, and that only an
  explicit Cmd-click (Ctrl-click off macOS) in the desktop app also opens the completed save with the default app,
  checked by the helm against a shared user-chosen list of final extensions that then defaulted to .md, .txt and .json;
  source: P0638.2, P0638.3
- 2026-11-12 (R-6ZMAP, R-BTDV3, R-E25N5, R-EDXZZ): at the maintainer's request the default list of file types to open,
  originally .md, .txt and .json (confirmed 2026-10-18), gained the image types .png, .jpg, .jpeg, .gif, .webp, .bmp and
  .avif (amending the 2026-10-18 decision), and those default image types were exempted from the prominent warning
  beside the file types field, which until then warned for every listed type outside md, txt, json and log; source:
  P0638.3, P0638.6, P0638.7
- 2026-12-08 (R-S05N7, R-6WGM2): decided that a contents copy puts on the macOS clipboard only images of the fixed
  built-in raster list (.png, .jpg, .jpeg, .webp, .gif, .bmp, .tif, .tiff, .ico, signature-checked), independent of the
  user's list of file types to open, so AVIF is refused, settling the open question between P0638.4 (an image "of a
  listed raster format", read as the user's list) and P0365.20 (the fixed list); source: resolved on the maintainer's
  behalf 2026-12-08, at their request, as a question needing no product judgment
- 2026-12-08 (R-1JGRX, R-NY7J3): the maintainer decided that the newer copy wins: any later clipboard write inside
  Farhelm (a selection, a copy shortcut or button, a terminal program's clipboard write) cancels a pending file contents
  copy, whose status says it was skipped, while copies in other apps stay out of scope; the desktop app cancels one only
  for a later contents copy, a known gap for a code change; source: maintainer decision 2026-12-08
- 2026-12-08 (R-PGWZB, R-E2PP7, R-DMFXM, R-MV5XQ, R-Q3Z6C, R-ZQQ17, R-FSQB0): the maintainer approved attachments in a
  directly integrated agent's session going through the same upload pipeline, with each uploaded host path shown as a
  removable chip on the next prompt (sent as the prompt's attachments) instead of typed at a cursor, pasted text going
  to the prompt editor, Paste via file upload and its Edit menu item working while the surface has focus, and a visible
  refusal while it is not connected; source: maintainer decision 2026-12-08, on the planning questions page of the
  `directly-integrated-harnesses-acp` plan
- 2026-12-12 (R-PRYFD, R-PGWZB): the maintainer approved stating the 32-attachment per-prompt limit and whole-batch
  refusal for directly integrated agent sessions in the product attachment rules (previously stated only in the desktop
  and protocol module rules R-1S9PD and R-MQ6EB); source: maintainer review of the `acp-attachment-limit` plan
- 2026-12-12 (R-1TGWM): the maintainer approved the wording that a two-row cut path joins only when the head row's path
  ends with no trailing sentence or label punctuation and the next row does not begin a new `~/` path or a drawn divider
  line. A standalone home-directory path printed next to a punctuated line, another `~/` path or a divider had been
  joined with it into one bogus path, which could not be clicked. The executor added "or `:line` location" to the head
  condition, stating the plan's settled rule that the head's path must reach the row's end whole. One consequence is
  that a path cut right after a `.`, another sentence mark or a colon no longer joins; source: planning questions of the
  `reply-file-path-links` plan (#5358)
- 2026-12-12 (R-F53V8, R-PEJ30): the maintainer approved the wording that a readable regular file over the 100 MB
  download limit gets a non-clickable disclosure of host, full resolved path, size and why it cannot be downloaded, with
  no underline or pointing hand, while every other path that cannot be downloaded stays silent; the hover's size line
  carries the over-limit notice `too large to download (100 MB limit)` in place of action hints, with a red stripe and
  size as a fourth tier. Such a file had shown nothing on hover, the same as a missing one, so a path to a file that
  existed looked broken. R-FAC96 and R-FAJVX were qualified to downloadable files to match, without changing their
  meaning; source: planning questions of the `reply-file-path-links` plan (#5358)
- 2026-12-13 (R-1TGWM, R-XH6XQ): added the two pre-existing cut-path exclusions already enforced in code (soft-wrapped
  rows never take part, and a next row starting with `,`, `;`, `!`, `?` or `:` is never a continuation) to R-1TGWM, and
  qualified R-XH6XQ to downloadable disclosed file paths to match R-F53V8's non-clickable over-limit card; source:
  maintainer review of the `reply-file-path-links` plan
- 2026-12-13 (R-1JGRX, R-NY7J3, R-KB6F9): the maintainer kept latest-click-wins for file contents copies: starting
  another contents copy that begins reading cancels a pending one at the click, even when that newer copy later fails
  and writes nothing, and a copy refused before reading cancels nothing. The cancelled copy's status now says a newer
  copy was started rather than that something newer was copied, which had been false when the newer copy failed;
  deferring the count until a copy writes was considered and rejected, because an abandoned older copy would then land
  over the clipboard after the newer one failed. R-KB6F9 moved from the components' internals to their contract so the
  terminal's rules route it; source: the triage page of 2026-12-12, which accepted latest-click-wins, and the
  maintainer's planning answers of 2026-12-13 for the `terminal-tabs-menus-and-streams` plan (triage outcome
  `trailing-copy-skipped-claims-newer-copy-that-failed.md`)
- 2026-12-13 (R-7RPY1, R-M5XPE): the maintainer approved, word for word, dropping the known gap that let a click through
  when a display-only surface (the quick-launch sequence pill, the launch pill, a keyboard-focus tooltip) covered a
  link's destination display, and naming those surfaces among the covers that refuse a click or a file transfer. The
  layer manager now counts their painted bounds as covering the display (R-PKRA3), and the module rule that recorded the
  gap was retired; source: the maintainer's triage decision of 2026-12-12 (outcome `trailing-tunnel-overlay.md`), with
  the rule wording approved in the `tunnels-and-transcript-links` plan's planning answers of 2026-12-13.
- 2026-12-22 (R-7RPY1, R-M5XPE): the maintainer decided that every link and file disclosure must have been presented on
  screen before a click counts. Until then only the tunnel hint waited, so after a frame drawn early to handle a key a
  click could open a relabelled hyperlink, or download and open a file, before its destination or warning was on screen;
  source: the triage decision on outcome `trailing-osc8-and-file-disclosure-skip-presentation-wait.md`.
- 2026-12-22 (R-7RPY1, R-M5XPE): the maintainer decided ("Fix all 3 uniformly") that the frame presented must have shown
  the disclosure whole, and that clipping or covering it starts the wait again. Until then any first presentation
  counted, so a link whose disclosure had been on screen only under an approval card could open as soon as the card was
  gone from a frame not yet shown; source: the triage decision on outcome
  `trailing-tunnel-hint-presentation-clears-while-covered.md`.
- 2026-12-25 (R-4NRBB): a drive that has hard links but keeps the mark in a separate file counts as one that can't hold
  it. This is the executor's reading, not a decision of the maintainer's. By Apple's published sources a hard link
  leaves that file behind; no such drive was seen. Marking the saved file a moment after it appeared would break the
  rule. Taking the name with an empty file, as on a drive without hard links, would keep the mark but spread R-SH24Q's
  accepted gap, which the maintainer confirmed only for drives without hard links. Source: plan `files-arrive-whole`.
- 2026-12-26 (R-FAJVX, R-NY7J3): the maintainer confirmed "Can't download file" for both Download and Open, and "Can't
  copy file" for Copy. Open starts with a download even for a file type that won't open (R-EDXZZ). Source: the
  `file-link-refusal-advice` plan.
- 2026-12-26 (R-FSQB0, R-DYVZK, R-EDBS2): an ordinary file's upload goes on after a switch to another session or tab, as
  downloads and dictated recordings already did. If it finishes while the user is away, on return they get the path with
  Copy and Dismiss or the chip in the chat draft. Leaving used to cancel the upload with a notice. The maintainer asked
  for this change in a TODO entry and accepted a notice for a failure while away, following the 2026-12-24 decision for
  downloads (R-9XT34). The alternative was to hold the failure in the strip until the user came back. The landing
  monitor chose to keep Copy for these paths too, as recorded in the plan. Sources include the TODO from the review of
  plan `files-arrive-whole`, review finding `session-switch-cancels-running-upload.md` and plan
  `background-file-uploads`.

## Notifications and alerts

- 2026-11-27 (R-VVY0N): confirmed that turning ntfy alerts on is deliberately not expected to affect agents already
  waiting: the first observation after waiting alerts are saved on is a quiet baseline; source: P0325.3
- 2026-12-08 (R-0880Z, R-645Y8, R-TJ3KT): the maintainer decided that a blocked alert keeps carrying the agent's reason
  as written (bounded by R-7CNC8, not the 200-character title cap) and that the disclosures of what alerts send say
  blocked alerts carry agent-written text, settling the open question between P0326.1 (a blocked alert carries the
  agent's reason) and P0328.1, P0554.1 (alerts add no screen contents, prompts, command lines or paths; the connection
  sends titles and host names); the Settings Notifications intro and the website's security page still describe titles
  and host names only, a known gap for a later wording change; source: maintainer decision 2026-12-08
- 2026-12-08 (R-5M4P1): the maintainer accepted, as a known limitation with no code change, that on a host whose
  connection a busy terminal keeps full the helm can see a wait up to about 30 seconds late, so its alert is late by as
  much (the supervisor's R-B18YY and the helm's R-9HWHF hold the mechanism); source: maintainer decision 2026-12-08
- 2026-12-13 (R-KAMR0, R-8XZ82): the maintainer approved, word for word, narrowing the clicks and drags that clear a
  blocked mark or count as attention to those forwarded to the running program while it has mouse reporting on, with a
  click while mouse reporting is off counting only through the open-and-waiting pane rule; rejected: making every
  deliberate click in the terminal count, which would need the app to tell clicks from wheel scrolling on its own path;
  source: the maintainer's planning answers of 2026-12-13 for the `notifications-and-activity-status` plan (triage
  outcome `trailing-blocked-mark-click-needs-mouse-reporting.md`)
- 2026-12-13 (R-KAMR0, R-8XZ82): the maintainer approved, word for word, an accepted gap: a switch to a session made
  before the desktop app's row has received the helm's wait or blocked update sends no switch signal, so it neither
  clears the blocked mark nor withdraws the alert; rejected: sending the switch signal on every switch, which closes the
  gap at the cost of a request per ordinary switch; source: the maintainer's triage decision (`fix spec`) of 2026-12-12
  on `trailing-switch-before-row-update-sends-no-attention.md` chose the gap, and the maintainer's planning answers of
  2026-12-13 for the `notifications-and-activity-status` plan approved the wording
- 2026-12-13 (R-Q43TG): the maintainer approved, word for word, dating a waiting alert's attention window from the
  helm's first Waiting observation of the spell rather than from when the agent began waiting, matching R-5M4P1 and
  R-441ZS, with an accepted gap for attention between the remote wait's start and the helm's processing of the first
  listing that sees it; rejected: passing the listing's start time into the alert, which would narrow the gap but could
  not close it, since the helm cannot know on its own clock when a remote wait began; source: the maintainer's triage
  decision (`fix spec`) of 2026-12-12 on `trailing-waiting-alert-attention-counted-from-listing.md` chose the gap, and
  the maintainer's planning answers of 2026-12-13 for the `notifications-and-activity-status` plan approved the wording

- 2026-12-29 (R-MT065, R-7YYNM): the maintainer chose to warn in Settings when the ntfy server URL ends in the topic,
  and to keep accepting the URL on Save. A self-hosted server can live under such a path, and an exported configuration
  can hold one. Rejected: refusing Save. Source: planning answer `ntfy-topic-in-server-url` for the
  `settings-and-ntfy-ux` plan, recorded on this date in #7290.

## Harnesses and agent integration

- 2027-01-01 (R-ANJE2, R-035YF, R-V10HW, R-WZ1M0, R-ZWYMS, R-QTED7): the maintainer approved giving Grok Build 2.x the
  instructions pointer and the blocked-agent instruction through `--rules`, knowing that Grok 2.0.31 saves them with
  each conversation for good. The accepted costs: a conversation started in Farhelm keeps the text when resumed in Grok
  without Farhelm; turning the instructions off or changing the blocked-agent wording reaches only new Grok
  conversations; conversations that began without the text never get it; and Farhelm refuses the user's own `--rules` in
  Custom permission flags, because Grok keeps only the last one. Live checks found no way to replace the saved text on
  resume. Neither a different value, an empty one, `--system-prompt-override` nor `--fork-session` did.
- 2026-10-01 (R-X67KB, R-RW2D3): confirmed Claude Code and Codex as the first-class harnesses, whose clear activity
  reading gaps are defects, and that integration features for every other harness are intentionally partial, an
  allowance that stops short of lost user work, launch or run failures, effects on other sessions, hosts or the helm,
  and security consequences; source: P0687.1, P0687.2
- 2026-11-27 (R-ZWYMS): confirmed that turning on Ask agents to notify when blocked affects only sessions started or
  restarted afterwards, not existing sessions, whether waiting or not; source: P0451.5
- 2026-12-08 (R-SRHNS): the maintainer decided that the environment may switch Goose's saved reporter on resume, as a
  named Goose exception and not a preferred mechanism, because a Goose resume takes no arguments, settling the open
  question between P0128.11 (integration is never switched through the environment) and I0855.10 (Goose is the one kind
  the environment switches); source: maintainer decision 2026-12-08
- 2026-12-08 (R-AHMF8, R-BEPWX, R-DJAXT, R-3TB7V, R-XM628): the maintainer decided that the four automatic edits of
  Claude's and Codex's configuration (the recipe-host first-run setting, the disposable-host home trust entry, and the
  one-time Claude and Codex cleanups) are allowed beside the opt-in edits, and that where Farhelm owns the agent's setup
  (a host it bootstraps with an agent configuration for the user) the no-configuration-edits limit does not apply,
  settling the open question between P0433.12 (only the opt-in Claude trust edit and Grok and Antigravity hook files)
  and P0059.5, P0059.6, P0059.7 and P0060.4 (the four automatic edits); source: maintainer decision 2026-12-08
- 2026-12-08 (R-WB6GW, R-Q6EV7): the maintainer accepted, as a known limitation with no code change, that Codex
  conversations recorded as started through MCP or from an unknown source are not followed for Restart, an exception to
  never learning a conversation being a defect; preferred over also admitting MCP, or every top-level source; source:
  maintainer decision 2026-12-08
- 2026-12-08 (R-EJJFQ, R-MM2GQ, R-GSEYX): the maintainer decided to keep an Antigravity effort allowed with no model
  chosen and to document its saved-model caveat as an accepted gap, rather than refusing that launch, and approved
  narrowing the suggestions to `gemini-4-neon`, `gemini-4-carbon` and `gemini-4-hydrogen`, dropping `gemini-4-argon` and
  `gemini-3.8-flash`, which the current `agy` no longer accepts; source: maintainer decision 2026-12-08, on the planning
  questions page of the `fix-antigravity-effort-flag` plan
- 2026-12-08 (R-8C32M, R-N95H3, R-4GJDX, R-R7KJH, R-RK2HF, R-BEPWX, R-FWND6, R-C0211): the maintainer decided, for
  terms-of-service reasons, that Farhelm stops storing and shipping vendor OAuth and consumer subscription credentials
  (Claude Code's `claude setup-token` token, Codex's auth.json and the recipe Subscription mode); Settings → Credentials
  lost its agent subscription logins list and editor, recipes lost the Subscription mode, R-BEPWX's first-run setting
  now names the two remaining credential modes (None and API endpoint) rather than three, and the Codex login editor's
  shared refresh token warning went with the editor, and R-C0211 kept only the helm's acceptance of agent logins until
  their removal from the helm; source: maintainer decision 2026-12-08, planning of remove-oauth-credential-shipping

retired: R-FWND6

- 2026-12-08 (R-RCF9H, R-VRQS8, R-C0211, R-AMAJ9, R-B45ZG, R-ZTN67, R-THQ98, R-EPPK8, R-CZ971, R-JGYNP, R-52Y2H,
  R-8SJ0X, R-JABXZ, R-XT92Q, R-BZABV, R-CEJ97): the helm half of the same decision; the maintainer asked for an explicit
  rule that Farhelm does not ship OAuth credentials on the user's behalf for terms-of-service reasons without a decision
  made with a human in the loop, which became R-RCF9H in the global part; schema 107 deletes saved Claude and Codex
  logins, strips them from recipes and rewrites delivery stamps (R-VRQS8), so the Codex login delivery promises
  (R-B45ZG, R-ZTN67, R-THQ98, R-EPPK8), the agent-login validation (R-C0211) and the vendor-owned login file gap
  (R-AMAJ9, whose remaining case, a Codex auth.json already on a host, R-VRQS8 now states) went, and the other rules
  dropped their logins and Subscription wording; R-CEJ97's summary was reconciled per R-4DGJ9 (its 2026-09-07 wording
  listed logins); source: maintainer decision 2026-12-08, planning of remove-oauth-credential-shipping

retired: R-C0211

retired: R-AMAJ9

retired: R-B45ZG

retired: R-ZTN67

retired: R-THQ98

retired: R-EPPK8

- 2026-12-08 (R-NQMYN, R-MXNY1, R-52Y2H, R-CZ971, R-JGYNP, R-GGTZ5, R-42X20, R-2DMB9, R-3241S, R-865TB, R-V0VJX): the
  maintainer decided that ordinary SSH hosts can select named credentials from Settings → Credentials, delivered over
  the supervisor connection into Farhelm's own state only (the token file alone for GitHub, with no `gh` Git setup), and
  amended the 2026-10-10 identity decision: adopting a new identity also resets an ordinary SSH host's credential
  choices to None and clears their delivery stamps and warnings, an exception to settings following the entry; R-NQMYN
  and R-MXNY1 were reconciled per R-4DGJ9; source: maintainer decision 2026-12-08, planning of ssh-host-credentials
- 2026-12-08 (R-8C32M, R-CQFT2, R-WTKZZ, R-G8CKR, R-FDMZZ, R-MQYRV): the GUI half of the same decision; the maintainer
  approved the product-rule changes that give an ordinary SSH host a Credentials section of its own in Host settings
  (the new R-WTKZZ; R-G8CKR, R-FDMZZ and R-MQYRV place it after Permissions and have the footer say that its choices,
  like the checkout folder, wait for their own Save) and make Settings → Credentials name the SSH hosts that use a
  credential beside its recipes and keep its Delete unavailable while any of them does (R-8C32M, R-CQFT2); source:
  maintainer decision 2026-12-08, planning of ssh-host-credentials
- 2026-12-08 (R-B9WN9, R-VVQ91, R-Y06B7, R-0T985): the maintainer approved experimental directly integrated harnesses,
  starting with ACP, as a terminal-styled structured surface with a local prompt editor beside raw terminal mode, never
  displacing it (message wrappers over raw PTY terminals stay a non-goal); a session's main surface became a main PTY
  terminal or a direct-agent surface backed by an agent host, both owned by the supervisor; source: maintainer decision
  2026-12-08, on the planning questions page of the `directly-integrated-harnesses-acp` plan
- 2026-12-08 (R-GXK7M, R-X38P6, R-JE2Q9, R-CGZ9J, R-C30Z4, R-EJJFQ, R-BEGHB, R-4HZX0): the maintainer approved the
  experimental Antigravity (ACP) agent type (`agy acp`) beside the existing integration, which became Antigravity (TUI):
  Antigravity (TUI) stays the unprefixed owner of the Gemini models, Antigravity (ACP) applies model, effort and Guarded
  over the protocol, keeps YOLO's flag and the wrapper prefix, takes no Custom flags, sends initial prompts and named
  starts over the protocol, reports Waiting exactly from permission requests and gets Farhelm's instructions in its
  system prompt instead of through hooks; source: maintainer decision 2026-12-08, on the planning questions page of the
  `directly-integrated-harnesses-acp` plan
- 2026-12-08 (R-ANJE2, R-V10HW, R-0QJFB, R-WZ1M0, R-H041Z, R-9PXZ6, R-FN3KM, R-KPPX6): the maintainer approved scoping
  the screen-reader and hook-setup rules to Antigravity (TUI) and extending the instructions pointer and blocked-agent
  instruction to a directly integrated agent's system prompt, honoring `FARHELM_AGENT_INSTRUCTIONS=off`; source:
  maintainer decision 2026-12-08, on the planning questions page of the `directly-integrated-harnesses-acp` plan
- 2026-12-08 (R-GGZXH, R-ANTM3, R-98DHP, R-PZTP9, R-0WA5C, R-5N5HH, R-26DT9, R-EA1D2, R-CYK8Y, R-YHNGN): the maintainer
  approved eleven built-in agent types, Guarded compiling to a protocol mode where an agent speaks one, a borrowed model
  catalog that does not make models shared, initial prompts over the protocol, and refusing a directly integrated agent
  as a command launch's declared type; source: maintainer decision 2026-12-08, on the planning questions page of the
  `directly-integrated-harnesses-acp` plan
- 2026-12-08 (R-Q5K2X, R-QD59H, R-EKYNT, R-Y27QW, R-0Z8G0, R-TG9PR, R-1R3C6, R-0B625): the maintainer approved
  protocol-level resume, named starts and initial prompts for directly integrated launches, with the wrapper prefix kept
  and Restart with offered for a protocol-resumable launch; source: maintainer decision 2026-12-08, on the planning
  questions page of the `directly-integrated-harnesses-acp` plan
- 2026-12-08 (R-E7RV8, R-5TEBF, R-GY219, R-8XZ82): the maintainer approved that Antigravity (ACP) reports Waiting
  generally and exactly through permission requests, and that acting on a direct agent (a prompt, a permission answer, a
  cancel, or a key, click or scroll inside its waiting surface) counts as attention; source: maintainer decision
  2026-12-08, on the planning questions page of the `directly-integrated-harnesses-acp` plan
- 2026-12-08 (R-X7A0R, R-GB343, R-P2FZ3, R-N40W8, R-ATSYP, R-Z6HX9, R-TVR0D, R-RRTQ6, R-VVYHG, R-0HQSX): the maintainer
  approved the product part `direct-agents` for experimental directly integrated harnesses; source: maintainer decision
  2026-12-08, on the planning questions page of the `directly-integrated-harnesses-acp` plan
- 2026-12-09 (R-YHNGN, R-NTGC2, R-GFBK1): the sentence that the launcher's Command tab and a command template's agent
  field do not offer a directly integrated agent type, which review had added to R-YHNGN's detail beyond its approved
  text, moved into the GUI launcher's and templates' module rules, leaving R-YHNGN as approved; on 2026-12-10 the clause
  saying the refusal names the launcher's Agent tab, also beyond the approved text, was dropped; no rule carries it,
  though the refusal text still names the tab; source: PR 2 of the `directly-integrated-harnesses-acp` plan, settled in
  its review
- 2026-12-09 (R-Z6HX9): the hover disclosure of a web address in a directly integrated agent's transcript is, for a
  remote session's loopback address in the Mac app, the terminal's hover naming host and port and saying a click opens
  it on the Mac, while a click opens the address as printed; the GUI direct-agent module's rule R-99F5K states it, and
  R-Z6HX9 carries no loopback text, only approval 17's "subject to hover disclosure" with a pointer to R-99F5K (added
  2026-12-10 so that a reader of R-Z6HX9 sees the exception); source: maintainer decision 2026-12-08, approval 17
  (direct-agent web links open on click subject to hover disclosure), on the planning questions page of the
  `directly-integrated-harnesses-acp` plan
- 2026-12-09 (R-RCF9H, R-VRQS8): the maintainer approved refined wording for both rules. R-RCF9H now says agent vendor
  OAuth credentials, so that read alone it cannot be taken to forbid GitHub OAuth tokens (`gh auth token`), and cites
  the two tests that pin it beside review. R-VRQS8 now says that a failed helm credential lookup defers clearing the old
  Claude subscription token until the next successful connection (R-JGYNP), speaks of a Codex auth.json already on the
  host, and cites the lookup-failure test. The environments-credentials intro's restatement of R-RCF9H was reconciled
  per R-4DGJ9; source: maintainer decision 2026-12-09, planning of oauth-credential-spec-wording
- 2026-12-10 (R-P2FZ3, R-N40W8, R-ATSYP, R-F20D9): the drawer defaults, the answered request's record line and the
  queued prompt's display, which review had added to those rules beyond the approved part, moved into the desktop app's
  direct-agent module rule R-F20D9, leaving the three as approved; source: PR 4 of the
  `directly-integrated-harnesses-acp` plan, settled in its review
- 2026-12-21 (R-Z6HX9): in `direct-agent-turn-layout` the maintainer chose one exception to copying only what the
  surface shows. A folded row cut at the edge copies its whole escaped line. None of its links work until the row opens
  or the line fits.
- 2026-12-26 (R-Z6HX9): the 2026-12-21 exception for copying a cut folded row, and the rule that its links do nothing,
  also cover a row that leaves out some of its counts or status in a narrow pane. Both follow from the earlier choice.
  Source is the `chat-shortened-file-edits` plan.
- 2026-12-21 (R-Z6HX9): in `direct-agent-readable-replies` the maintainer confirmed that clicking a shortened path or a
  Markdown label that differs from its target only reveals the full line. The user can then click the displayed address
  or path under the same rules as before. This keeps the destination visible before a click can open it or download a
  file. Copying a folded row keeps the shortened paths even when the copy includes text past the pane's edge.
- 2026-12-10 (R-QXX9C, R-T95MM, R-42X20): the new R-QXX9C states as a product rule that taking over this machine's local
  host removes the credential files another Farhelm delivered there (best effort), which until then only the credentials
  module's R-VFXDK said; R-T95MM's Take over text points to it. Rejected: dropping the removal, which would let another
  installation's credentials reach this helm's local sessions with nothing showing them. The same answer approved, as
  written, R-42X20's detail sentence that a host Farhelm no longer reaches keeps the delivered files until a helm
  connects its supervisor again, as a restatement of what R-NJ35R and R-D9RM5 already imply; source: resolved on the
  maintainer's behalf by the plans landing monitor 2026-12-10 (a decision to revisit), ssh-host-credentials
- 2026-12-10 (R-TJCEE, R-865TB, R-2DMB9): R-TJCEE said Farhelm manages no credentials for a clone, while R-865TB already
  said managed checkout clones see a delivered GitHub token and R-2DMB9 configures the `gh` Git helper on recipe hosts.
  Reworded to agree with them: Farhelm adds no credentials to the URL or Git's configuration, a managed token reaches
  the clone only as `GH_TOKEN`, and on recipe hosts through that helper; source: reconciliation per R-4DGJ9 in
  ssh-host-credentials, following the R-865TB and R-2DMB9 change the maintainer approved at planning (2026-12-08); the
  wording was approved as written on the maintainer's behalf by the plans landing monitor 2026-12-10 (a decision to
  revisit), ssh-host-credentials
- 2026-12-10 (R-QXX9C): its detail now says that a removal at Take over of the local host that fails or does not finish
  is logged on the helm and leaves the file in place, with nothing showing it, since the local host has no credentials
  of its own for a warning to describe. Rejected for now: showing the failure as a Credentials not delivered warning on
  the local host, which would change the attention list rule R-JPHQX and the code; source: resolved on the maintainer's
  behalf by the plans landing monitor 2026-12-10 (a decision to revisit), ssh-host-credentials
- 2026-12-10 (R-EAST9, R-Z6HX9, R-99F5K): a remote session's loopback address in a directly integrated agent's
  transcript now offers the terminal's Cmd-click tunnel in the Mac app, with the terminal's hover, consent and failure
  notice, while a plain click still opens it on the Mac. This supersedes approval 17 of the
  `directly-integrated-harnesses-acp` plan as far as it had the transcript offer no tunnel (the 2026-12-09 R-Z6HX9 entry
  above). The TODO entry asked for Shift-click; the maintainer chose Cmd-click, the terminals' gesture, since
  Shift-click has other meanings in the app; source: maintainer decision 2026-12-10, on the planning questions page of
  the `acp-shift-click-tunnel` plan
- 2026-12-10 (R-X7A0R, R-QXVGM): the maintainer decided that the launcher marks a directly integrated agent prominently
  rather than quietly, superseding the quiet launcher marking of the 2026-12-08 approval of the `direct-agents` part: an
  amber Experimental badge wherever the agent appears in the launcher (its chip, search results, recent setups and
  Restart with's held agent) and an amber warning callout right under the agent chips once it is chosen, while open
  sessions keep their quiet marking. R-QXVGM now lists the badges and callouts among the launcher's yellow warning
  colors, so red stays reserved for permission danger. R-X7A0R's summary also gained the agent CLI listing's lack of a
  field (R-WF3TF), which its detail already said. The trigger was a TODO entry saying nothing in the launcher made
  Antigravity (ACP)'s experimental state obvious; source: maintainer decision 2026-12-10, at planning of the
  `acp-launcher-experimental-badge` plan
- 2026-12-10 (R-7SXR6): the maintainer approved, word for word, the rule that Antigravity (ACP) takes a prompt while a
  turn is open, the prompt ending the open turn as finished and the commands the agent left running keeping on into the
  new turn, with its detail: while only those commands hold the turn open the session shows it as working and Running
  (an accepted gap), a cancel also ends them, and a prompt waits while a permission request is pending. Review later
  added "(exception in detail)" to the summary, pointing at that wait with no change of meaning; source: maintainer
  decision 2026-12-10, planning of antigravity-acp-mid-turn-prompts
- 2026-12-10 (R-ATSYP): the maintainer approved, word for word, the summary's exception that an agent taking a prompt
  mid-turn (its harness part says which) gets each typed prompt at once, in order, ending its open turn there, instead
  of the local queue; the detail adds the pointer to R-7SXR6 and that `Esc` cannot take back a prompt already sent, the
  two additions the approval allowed (the desktop app's one-prompt-in-flight wait stays in its own module rules). Review
  later added "(exception in detail)" to the summary and "and when such a prompt still waits" to that pointer, with no
  change of meaning; source: maintainer decision 2026-12-10, planning of antigravity-acp-mid-turn-prompts
- 2026-12-10 (R-0STE1): the maintainer approved, word for word, a new rule that the direct-agent surface shows whether
  the agent is connecting, starting, ready for prompts or failed to start, with a visible transition once startup
  finishes and a ready cue before the first turn, choosing a turn-header state, the prompt editor's gutter lighting up
  and an `Agent ready` row until the first turn begins as the cue. The detail adds that a `/clear` whose setup fails
  reads as failed in the same words, which therefore name a failed setup rather than a failed start, since a failed
  `/clear` leaves the agent as unable to take prompts as a failed start does; source: maintainer decision 2026-12-10,
  planning of acp-agent-ready-cue (the `/clear` wording: the executing session, widening no further than the approved
  meaning)
- 2026-12-10 (R-ATSYP): the maintainer approved, word for word, that prompts typed while the agent is starting queue
  locally and go in order once it is ready, and the reordered `Esc` clause (drop the last queued prompt, or cancel the
  running turn). Main had meanwhile added the mid-turn exception, so the summary merges both approved texts, with the
  exception limited to prompts typed while the agent works; the detail adds that the starting queue holds whatever the
  harness part says about mid-turn prompts; source: maintainer decision 2026-12-10, planning of acp-agent-ready-cue, as
  merged by the plan's orchestrating session
- 2026-12-10 (R-0HQSX): the maintainer approved, word for word, that an agent that fails to open or keep its protocol
  session leaves its transcript viewable as an exited one does, with a calm status line in place of the prompt editor;
  source: maintainer decision 2026-12-10, planning of acp-agent-ready-cue
- 2026-12-11 (R-QHC43): added the direct-agent surface's slash-command menu: built-in `/clear`, `/model` and `/effort`
  plus the agent's own commands, opened by typing `/` at the start of a one-line prompt, with the active model and
  effort shown beside the mode in the status line. `/mode` was left out of this first slice, and an unknown `/command`
  goes to the agent as a prompt rather than being refused; source: maintainer approval at planning of the
  `acp-slash-commands` plan
- 2026-12-11 (R-QHC43): said that a `/model` or `/effort` choice lasts for the agent's run and survives `/clear`, while
  Restart starts again from the launch's model and effort and Restart with opens on the launch's settings, rather than
  carrying the choice across Restart, which stays a possible follow-up; source: the landing monitor's answer on the
  maintainer's behalf 2026-12-11 (a decision to revisit), to the block of the `acp-slash-commands` plan
- 2026-12-11 (R-0STE1, R-0HQSX, R-20EX4): pointed R-0STE1's summary at its detail for a failed `/clear` and a lost
  connection, said in its detail that an earlier conversation the agent replays as it starts is no turn of this run, so
  the ready cue still appears after it (the desktop app first read replayed prompts as turns and showed no cue after a
  load), and replaced R-0HQSX's sentence on prompts still waiting with a pointer to R-A70GF, which owns what happens to
  them, and said in R-20EX4's detail that the new run's notices show also when the agent continues its conversation by
  replaying it (a load had dropped them, against the approved summary); no change of the approved meaning; source:
  review of the acp-agent-ready-cue plan's desktop change, fixed by its executing session
- 2026-12-11 (R-0STE1): said in its detail that a `/clear`'s fresh conversation shows the ready cue again until its
  first prompt or turn, since the approved pre-first-turn cue reads per conversation (no change of the approved
  meaning), and that reconnecting to a run whose turns have all aged out of the session's transcript shows it again too,
  since the desktop app counts turns from what it holds. That second case does change the approved meaning, under which
  the cue clears once the first turn begins: the maintainer's delegate (the landing monitor) accepted it at landing on
  2026-12-11 as a gap, a decision to revisit, rather than adding a "this run has had a turn" flag to the protocol, and
  the summary now points at both cases; source: spec-compliance review of the acp-agent-ready-cue plan's desktop change,
  added by its executing session; accepted by the landing monitor's answer on the maintainer's behalf, 2026-12-11
- 2026-12-11 (R-ATSYP): said in its detail that, to an agent that takes prompts only between turns, prompts typed while
  it starts wait for the turn a launch prompt started there to end, which the approved summary ("once it is ready or the
  turn ends") already covers; no change of the approved meaning; source: spec-compliance review of the
  acp-agent-ready-cue plan's desktop change, added by its executing session
- 2026-12-11 (R-0STE1, R-20EX4): corrected R-0STE1's detail, which gave a failed `/clear` reading as failed the reason
  that a `/clear` sets up a new protocol session; it opens a fresh conversation in the same protocol session (R-BWGME),
  and reads as failed when that fails the run (R-3CZP5). R-20EX4's detail now says an earlier run's notices are hidden
  after a Restart, where "stay hidden" missed a failed earlier run whose notices were showing; no change of the approved
  meaning; source: the whole-stack spec-compliance review of the acp-agent-ready-cue plan
- 2026-12-11 (R-0HQSX): moved the status line's wording duties (say which of exit, failed setup or lost connection
  happened, without blame and without promising a way back) out of the rule's detail into the desktop app's direct-agent
  module contract (R-F20D9), since the approved summary carries none of them; the detail now points there and at
  R-A70GF. No change of the approved meaning; source: the landing spec-compliance review of the acp-agent-ready-cue
  plan, as directed by the landing monitor's answer on the maintainer's behalf, 2026-12-11
- 2026-12-11 (R-0STE1): said in its detail that when a launch prompt's turn already runs at the move to ready, the
  header shows that turn and no `Agent ready` row appears, where the detail had said every start turns the header green
  and shows the row; the approved summary (the cue clears once the first turn begins) already covers it, so no change of
  the approved meaning; source: the landing spec-compliance review of the acp-agent-ready-cue plan, fixed by the landing
  monitor
- 2026-12-11 (R-14Z7Z, R-6D18Q): widened R-14Z7Z to name tunnel open failures alongside read and close failures
  (matching existing terminal and direct-agent transcript behavior), narrowed R-6D18Q to link approval cards and
  tunneled loopback clicks so it no longer contradicts plain clicks on links in terminals and transcripts opening
  directly from the desktop app, and cited the direct-agent transcript tests under R-Z0J91, R-6D18Q, R-RN9SB and
  R-14Z7Z; no behavior changed; source: maintainer decision 2026-12-11, during review of the `acp-shift-click-tunnel`
  plan
- 2026-12-11 (R-ANTM3): the maintainer approved adding `-c approvals_reviewer="auto_review"` to Codex's Guarded flags,
  so new Guarded Codex launches ask Codex to review eligible actions instead of leaving the reviewer to the user's
  configuration; running sessions and saved commands keep their old flags, and on a host that asks before YOLO launches
  an agent's clone or inherited spawn of an older Guarded Codex launch is refused because its commands differ from what
  Farhelm now composes; source: maintainer decision, on the planning questions page of the `codex-guarded-review` plan
- 2026-12-11 (R-P2FZ3): the summary now also says a fold the user changes stays as they left it, an obligation only the
  detail had stated; no change of meaning; source: the landing spec-compliance review of the `acp-prompt-alignment`
  plan, fixed by the landing monitor
- 2026-12-11 (R-GGZXH, R-WQSFF, R-HPYP7, R-1F3HD, R-0TFT7, R-26DT9, R-QD59H): in the `remove-cursor` plan the maintainer
  approved removing Cursor from the eleven built-in agent types confirmed on 2026-12-08, retiring its model and
  permission choices. Existing sessions and saved choices stay readable. Recovery of a previously accepted create can
  still use its original Cursor launch.
- 2026-12-11 (R-6W088, R-ZZXEG, R-BA5NJ, R-P3M2C, R-89YGK): the maintainer approved a compatibility exception in the
  `remove-cursor` plan. The helm refuses new launches, copies and template writes that select or declare Cursor, even
  for agents taught that choice by an earlier release.

retired: R-1F3HD

retired: R-0TFT7

- 2026-12-11 (R-ATSYP, R-QHC43, R-0STE1): the maintainer approved discarding waiting prompts on each built-in `/clear`,
  without confirmation, even if the new conversation is refused or fails. A prompt queued for the old conversation could
  otherwise go to the new one without its context. The app discards on dispatch and the supervisor on receipt by the
  ready driver. A disconnect between the two can leave the host's prompts in place, and recovery before a checkpoint can
  bring them back. Each side reports what it discarded. A send that could have been discarded and is missing on reattach
  stays out of the editor. R-0STE1 now says explicitly that the ready cue starts over when a new conversation opens.
  Source is the approved `acp-clear-queue` plan.
- 2026-12-21 (R-0STE1, R-P2FZ3): in `direct-agent-turn-layout` the header shows elapsed time beside the operation and
  plan while the turn runs, then returns to `● Ready`. The separate `Agent ready` row still clears on the first prompt
  or turn.
- 2026-12-22 (R-0STE1): in the `direct-agent-pinned-spinner` plan the maintainer approved, word for word, a summary
  without the `Agent ready` row. The header already reads `● Ready` whenever the agent can take a prompt, and the row
  would sit directly above it once that line moves below the transcript. This supersedes the row chosen on 2026-12-10.
  The gap accepted on 2026-12-11, where reconnecting to a run whose turns had aged out showed the row again, went with
  it.
- 2026-12-22 (R-0STE1, R-P2FZ3): in the same plan, a permission request that waits with no turn open shows in the header
  ahead of `● Ready`, and a stopped connection reads `not connected`. Trailing review had found the header calling the
  agent ready in the first case and repeating its last action in the second.
- 2026-12-22 (R-P2FZ3, R-TVR0D): the maintainer chose to pin the line with the current action, plan and elapsed time
  directly above the prompt editor instead of in a header at the top of the pane (`efforts/direct-agent-experience.md`,
  "Pinned turn spinner"). The pane could look idle right after Enter and again after a thinking update.
- 2026-12-22 (R-0STE1, R-P2FZ3): asked separately about the states between turns, the maintainer chose to move the whole
  header, `● Ready` and the startup, failed, lost and ended states included. The pane then has one place for status, and
  its height doesn't change when a turn starts or ends.
- 2026-12-22 (R-P2FZ3, R-0STE1): the maintainer chose option A of an animated comparison, a dot spinner on the pinned
  line that keeps moving through quiet stretches and says `Sending` from the submit until the turn starts. The pane
  could look idle right after Enter and again after a thought.
- 2026-12-22 (R-4WW0S): the maintainer approved, word for word, a summary allowing up to ten steps a second, up from a
  few, so the spinner can move as it did in the comparison. The answer included a fallback to the pulse's four a second
  if ten cost more than a tenth of a CPU core on a transcript at its limit. Ten cost that much even over a short one, so
  the activity line takes four (R-F20D9).
- 2026-12-12 (R-QHC43): the summary now also says the menu row warns about the discard and each side reports how many
  prompts and attachment references it discarded, duties only the detail had stated; no change of meaning; source: the
  landing spec-compliance review of the `acp-clear-queue` plan, fixed by the landing monitor
- 2026-12-12 (R-ATSYP): the maintainer approved, word for word, that with the editor empty Escape retracts the last
  displayed waiting prompt only if it is still last, that a stale retraction does nothing, and that with no local queue
  shown or pending Escape can still interrupt a turn before it appears. A prompt sent at once to an agent that takes
  prompts mid-turn could leave the queue before any frame showed it gone, so a press meant to take it back cancelled the
  turn instead. The earlier promise stays that, with no local queue shown or pending, Escape cancels the running turn.
  The whole-stack spec review later merged that promise and the approved early-interrupt sentence into one sentence
  ("Escape cancels the running turn, and can interrupt a turn even before it appears"), with no change of meaning.
  Source: the approved `queued-prompt-delivery` plan.
- 2026-12-12 (R-ATSYP): the maintainer approved, word for word, that prompts and attachments waiting in the app belong
  to one run, survive an ordinary reconnect to that run, and are never sent to another run that replaces it, with a
  warning. A Restart before a direct agent finished starting left the app's queue in place, and the replacement's
  catch-up, whose transcript need not show the Restart separator, let it go to the new run, possibly another
  conversation with other permissions. The direct-agent snapshot now names its run (protocol 105) so the app can tell
  the two apart. Source: the approved `queued-prompt-delivery` plan.
- 2026-12-12 (R-ATSYP): holding `Esc` or Ctrl+C in a direct agent's editor now acts once, so each prompt taken back,
  draft cleared or turn cancelled needs a press of its own; a held Escape had taken back every queued prompt and then
  cancelled the turn. The behavior is the maintainer's triage decision on `trailing-held-escape-retracts.md` ("Require a
  fresh press for each removal or interruption. Keep ordinary copying and typing unchanged."); the wording is the
  executor's, added at the spec-compliance review as a feature-level edit that directly reflects that decision. Source:
  PR 5 of the `queued-prompt-delivery` plan.
- 2026-12-13 (R-8XZ82, R-KAMR0): the maintainer approved, in planning round 3 of the `acp-supervisor-prompt-queue` plan,
  that retracting a queued prompt from a directly integrated agent counts as typing into its terminal, alongside sending
  a prompt, answering a permission question, cancelling the turn or clearing the conversation: it silences that
  session's alerts and clears its blocked mark. Source: the approved `acp-supervisor-prompt-queue` plan.
- 2026-12-23 (R-8XZ82, R-KAMR0): answering, declining or cancelling a form question a directly integrated agent asks
  counts as typing into its terminal, as answering a permission question does: in each case the user dealt with what the
  agent was waiting for. Planned as a direct consequence of adding form questions, not as a separate maintainer
  decision. Source: the `direct-agent-antigravity-questions` plan.
- 2026-12-24 (R-8XZ82, R-KAMR0): refusing a permission request, or giving up on an unanswered setting change or
  `/clear`, by a stop counts as attention as stopping the turn did. Source: plan `stop-first-then-clear`.
- 2026-12-23 (R-CGZ9J, R-7SXR6, R-E7RV8, R-QHC43): a form a directly integrated agent asks the user to fill in makes the
  session Waiting, holds queued prompts and blocks a fresh conversation, as a permission question does, and also blocks
  mode and setting changes. A question written in a reply still changes nothing: guessing from prose would raise false
  alarms. Follows from the approved question design in `efforts/direct-agent-experience.md`. Source: the
  `direct-agent-antigravity-questions` plan.
- 2026-12-11 (R-0G9ZE, R-4YZGR, R-EKYNT, R-VPWKV, R-EM332): OpenCode 2.5.1 refused `--model` on interactive launches.
  The maintainer approved supplying a chosen model through `OPENCODE_CONFIG_CONTENT` after any wrapper, with a fixed
  shell command that preserves literal arguments. Replacing an inherited setting could discard explicit denials, so a
  conflict exits visibly before OpenCode starts. Leaving Model blank keeps the ordinary launch path. The decision is
  recorded in the `opencode-model-choice` plan.
- 2026-12-11 (R-WCS3E, R-J5SR4, R-GGZXH, R-1HHAJ, R-ANTM3, R-SJG9F, R-VCH5M, R-Q5K2X, R-T396D): in the `grok-build` plan
  the maintainer chose a separate Grok Build 2.x type. A script or a saved command intended for 1.x must never silently
  select a different agent or run without its permission checks. This excludes 1.x from the ordinary support window. The
  hook file and the user's choice about installing it stay the same.
- 2026-12-11 (R-SN1KA, R-FYFY9, R-6W088, R-ZZXEG, R-BA5NJ, R-P3M2C, R-89YGK, R-WAKXR, R-0B625, R-GAJC1, R-2RVX3,
  R-2DFP2, R-ZW3YM): the maintainer approved refusing new starts of old Grok, even for previously accepted requests and
  agents taught the old selection. Sessions, saved choices and earlier results remain readable. Starting over requires
  the user to edit the old choice. Source is the `grok-build` plan.
- 2026-12-11 (R-RQBTB, R-SMPC8, R-S249S, R-1DHJ0, R-C34JG, R-X8YP0, R-VFKDN): in the `grok-build` plan the maintainer
  required proof that 2.x could reopen an old conversation with the unchanged command and permissions. The signed-in
  checks established no such 1.x invocation. A late report can correct the selection but cannot by itself make Restart
  available.
- 2026-12-11 (R-4D6R9): in the `grok-build` plan the maintainer approved keeping the same timing for the checks on
  Grok's new records. Restart verifies an admitted target again. Session lists and replayed creates still use the stored
  binding.
- 2026-12-12 (R-ZWC3B, R-BJG3D, R-MJ1HM): the landing monitor approved the `grok-build` plan's checks on the
  maintainer's behalf. In Grok Build 2.0.15 a backend ran the hook and only its launcher carried `--no-leader`. A shared
  backend could look local. The socket tied the reporting backend to the invocation. The transcript named the
  conversation only in its path, so checking the saved target also required the metadata and session database.
- 2026-12-12 (R-X7AK4, R-75ND8, R-3XDE5, R-KFY26, R-3VMY2, R-NWSAY, R-S249S, R-TPNTJ): the landing monitor accepted the
  lookup failure exception and report timing on the maintainer's behalf in the `grok-build` plan. With another data
  directory Grok Build 2.0.15 showed a lookup error and reported a new conversation before the user touched the picker.
  Ignoring such reports would also miss deliberate changes. On a fresh launch the ID arrived at startup and the
  transcript path only after the first reply, so waiting for the path must not trigger a missing-report warning.
- 2026-12-12 (R-AZTQ6, R-816JY, R-Q6EV7): the `grok-build` plan brought the existing equal-timestamp rule and the
  notification and retry details into the summaries and corrected the pointer to the notification rules. No change of
  meaning.
- 2026-12-12 (R-RCF9H, R-DADGY, R-GWV9V): the maintainer decided two cases fall outside R-RCF9H's "on the user's
  behalf": authentication already in a user-supplied custom base image, which belongs to the base's author and which
  Farhelm neither inspects nor strips, and an arbitrary token the user pastes into an API endpoint token field, which
  Farhelm stores and delivers without guessing at its format. A review had found R-DADGY and R-GWV9V preserving a base's
  authentication without reconciling it with R-RCF9H, and R-RCF9H silent on pasted endpoint tokens; source: the
  maintainer's triage decision of 2026-12-12 (outcome `trailing-no-subscription-rule-unreconciled.md`), with the rule
  wording approved in the `spec-text-accuracy` plan's planning answers of 2026-12-13.
- 2026-12-13 (R-QHC43): the maintainer approved, word for word, qualifying the detail's promise that a `/model` or
  `/effort` choice survives `/clear` and that Restart starts again from the launch's model and effort: each holds only
  while the new or restarted conversation still offers that choice, and otherwise Farhelm warns and leaves the agent's
  own setting, as R-BWGME and the supervisor already did. The "Work in a session" docs page was qualified the same way;
  source: the maintainer's planning answers of 2026-12-13 for the `spec-text-accuracy` plan (triage outcome
  `trailing-direct-agent-spec-summary-mismatches.md`).
- 2026-12-13 (R-7SXR6): the maintainer approved, word for word, adding to the detail that a prompt also waits after a
  cancel was sent on the open turn, until that turn finishes, beside the pending-permission wait the 2026-12-10 approval
  named, with the summary's pointer made plural ("(exceptions in detail)") in the same approval. The supervisor already
  held such a prompt (R-S4ME6) and the rule's own test checked it; source: the maintainer's planning answers of
  2026-12-13 for the `spec-text-accuracy` plan (triage outcome `trailing-interrupt-wait-contract.md`).
- 2026-12-12 (R-N40W8): the maintainer approved saying that, for permission shortcuts and option navigation, an empty
  editor has neither text nor completed attachments, and that Alt with a digit still answers with either in the draft.
  Until then the desktop read an editor holding only finished attachments as empty, so Enter pressed to send a file
  answered a waiting request with its highlighted choice; source: maintainer approval at planning of the
  `permission-request-integrity` plan, PR 3
- 2026-12-12 (R-N40W8): the maintainer approved saying that answering by keyboard requires a fresh keypress, including
  for Alt plus a digit, and that holding a key never selects an answer. Until then a key held across a click that
  emptied the editor (a `/model` choice picked while the filter letter was still down) could answer on its next
  auto-repeat once the 400 ms guard had passed; source: maintainer approval at planning of the
  `permission-request-integrity` plan, PR 4
- 2026-12-13 (R-N40W8): the maintainer approved saying that keys and clicks apply only to the displayed request and
  option on the same connection, that an ambiguous or stale choice does nothing, that the 400 ms guard covers clicks as
  well as keys, and that it starts again on a new connection, a new request, or a changed action, details or answers,
  but not on an unchanged redraw. Until then the desktop remembered a request's answers by request ID from its first
  drawing, so after a recovery reused the ID for a reordered or different request, a key answered by the old order past
  a guard that never restarted; source: maintainer approval at planning of the `permission-request-integrity` plan, PR 5
- 2026-12-13 (R-K14V2): the maintainer approved, word for word, scoping the missing stored resume command to built-in
  Cursor and OpenCode agent launches. A saved command launch that declares Cursor can still hold a user-written resume
  command, which Clone and Replace with keep editable and Farhelm never runs, since Restart and Restart with stay
  refused for Cursor (R-HPYP7). Until then the rule read as if no Cursor launch could hold one; source: the maintainer's
  planning answers of 2026-12-13 for the `retired-cursor-polish` plan (triage outcome
  `trailing-cursor-command-resume-rule.md`)
- 2026-12-13 (R-X7A0R): the maintainer approved, word for word, rewording R-X7A0R's summary to scope the launcher's
  Experimental badge to the places where the user chooses the agent and Restart with's held agent, to name the
  accessible-name requirement and the non-focusable callout note, and to point to the detail for exclusions and wording.
  The summary had said "wherever the harness appears", which read as also badging text that names the agent after it is
  chosen, which the detail exempts. The detail's reason for that exemption no longer says the chip badge and callout are
  on screen beside the pinned footer, since a tall launcher form scrolls them out of view while the footer stays; it now
  says the form already marks the choice. Execution started from the shorter summary that
  `docs(spec): tighten oversized summary bullets` (#5463) had written after the approval; the approved wording replaces
  it. The same approval's selected-row color exception is the next entry; source: maintainer approval at planning of the
  `experimental-agent-labels` plan, PR 01
- 2026-12-13 (R-X7A0R, R-QXVGM): the maintainer approved, word for word, an exception to the launcher's amber
  Experimental badge: on an accent-filled selected chip or highlighted row the badge takes inverse contrast styling (the
  selected template tag's ink, edge and wash) instead of amber. The launcher had drawn it that way since the badge was
  added, because amber cannot be read on the selection fill, while both rules still said the badge is amber; the
  maintainer chose recording the exception over an opaque amber pill on selected surfaces, since the inverse styling
  matches the launcher's other selected tags and a chosen chip's badge sits right above the amber warning callout;
  source: maintainer approval at planning of the `experimental-agent-labels` plan, PR 02
- 2026-12-13 (R-WHFSN): the maintainer settled that a press on a launcher search result whose row is removed and redrawn
  before the release is dropped silently, by giving each row a stable identity, while a click on a row that vanished
  before any redraw keeps the fixed stale-choice message. The alternative, tracking the pressed choice to show the
  message in both cases, would have needed custom mouse tracking; the silent drop matches the empty field's templates.
  Until then a row's identity was its position, so the release clicked whatever slid into that slot; source:
  maintainer's planning answers of 2026-12-13 for the `experimental-agent-labels` plan
- 2026-12-24 (R-WHFSN): the maintainer extended the silent drop of a press whose row is removed and redrawn before the
  release to the empty field's recent setups, whose rows were still named by position; source: triage outcome
  `trailing-launcher-start-recents-slot-keyed.md`, plan `launcher-lists-stay-steady`
- 2026-12-13 (R-14Z7Z): the maintainer approved, word for word, limiting the tunnel notice's open failures to tunnel
  opens started from the desktop app (a terminal or a directly integrated agent's transcript), and saying that an
  approval card's Tunnel and open reports a failure after approval to the requesting `farhelm agent open-url` caller
  (R-WD0ER) instead. That was already the behavior: the 2026-12-11 widening named open failures only to match the
  terminal and transcript, and the desktop never learned of a failure after a card's approval; source: the maintainer's
  triage decision of 2026-12-12 (outcome `trailing-tunnel-approval-failure.md`), with the rule wording approved in the
  `tunnels-and-transcript-links` plan's planning answers of 2026-12-13.
- 2026-12-13 (R-6D18Q, R-EAST9): the maintainer approved, word for word, saying that a plain click on a terminal link
  opens directly from the app, and a remote loopback link in a terminal offers the Cmd-click tunnel, only while the
  terminal link-handling choice lets Farhelm handle clicks (R-VSRPH), while a directly integrated agent's transcript
  always handles them. That was already the behavior; both rules had stated the terminal case without the setting.
  R-6D18Q's summary keeps the R-47Y29 clause approved on 2026-12-12 beside the new wording; source: the maintainer's
  triage decision of 2026-12-12 (outcome `trailing-tunnel-gesture-summary.md`), with the rule wording approved in the
  `tunnels-and-transcript-links` plan's planning answers of 2026-12-13.
- 2026-12-22 (R-47Y29, R-EAST9, R-2VP7A): the maintainer decided that the Mac app's loopback protection goes by a link's
  parsed host, so it covers every link that opens on loopback and not only those a tunnel can carry. Before, a program's
  hyperlink written loosely (`http:localhost:5173`), an address over 4096 bytes and one on port 0 counted as ordinary
  links, and a Cmd-click meant for the remote host silently opened this Mac's own server. Asked whether to stop making
  loosely written hyperlinks clickable instead, the maintainer chose to keep them clickable with the full protection
  (R-017WP unchanged), and approved R-47Y29's summary word for word; source: the maintainer's triage decision on outcome
  `trailing-non-strict-loopback-uri-bypasses-mac-refusal.md`, and the planning answers of 2026-12-22 for the
  `non-strict-loopback-mac-refusal` plan.
- 2026-12-13 (R-AHMF8, R-TMZS8, R-ZED3J, R-VPWKV, R-EM332, R-V0VJX, R-T7RS3, R-ANJE2, R-Q6EV7, R-75ND8): Codex 0.177
  deprecated the `-c` overrides Farhelm used for each launch's hooks, effort, workspace trust and custom endpoint. The
  maintainer approved carrying them in a temporary Farhelm-named per-session profile in `$CODEX_HOME` that Codex layers
  over the user's own configuration: an allowed automatic write that leaves `$CODEX_HOME/config.toml` untouched, is
  unlinked best-effort on unwind, Restart and Delete, and may be left behind by a crash. A launch that carries such
  settings now needs a writable UTF-8 `$CODEX_HOME`, and in Codex 0.177.1 a trusted project's `.codex/config.toml` can
  override what the profile carries. Source: the approved `codex-profile-launches` plan. Two departures from the
  approved texts, found during implementation and settled in the maintainer's answer of 2026-12-13 to the plan's blocked
  question. The R-EM332 case of a wrapper that overrides `CODEX_HOME`, approved as a visible launch failure, turned out
  not to fail: Codex ignores a profile name it finds no file for, so such a session ran without the profile. The
  maintainer chose to ask Codex instead, replacing the approved "login-shell `$CODEX_HOME` only" text of R-T7RS3 (and
  the matching homes in R-VPWKV, R-EM332 and R-V0VJX): right before Codex starts, the launch runs its own program,
  behind its own wrapper prefix, as `codex app-server --listen stdio://`, sends one `initialize` request and writes the
  profile into the `codexHome` the reply reports, so a wrapper prefix or a `codex` wrapper on `PATH` that moves the home
  is followed; when Codex cannot be asked, the profile goes to the login shell's `$CODEX_HOME` (`$HOME/.codex` when
  unset or empty) and a warning goes to the session's hook log, as the answer's "log a warning" asked, leaving the
  terminal as R-EM332 keeps it. Only a home the probe cannot see (a command launch's inline `CODEX_HOME=`, whose text is
  never read, or a launch Codex could not be asked about) still runs without the profile (R-EM332, R-V0VJX), and so does
  a wrapper that runs Codex in a container or sandbox with its own home, since the shim writes the reported path on the
  host (the launch fails instead when the host cannot write it). The maintainer required the code comments to say why
  the probe exists; the launch module's R-JNRYZ and the agent-kind module's R-3E2NR record the mechanism. And R-EM332's
  visible failures also cover a structured launch whose stored Custom permission words carry `-p`/`--profile`, which
  Codex refuses beside Farhelm's own `--profile`, as the approved text did for command launches (new launches are
  refused those words, R-QTED7); the maintainer accepted that visible failure in the same answer, to be called out in
  the release notes. Codex 0.172.0, the oldest release in the support window that day, was checked to read
  `<name>.config.toml` for `--profile` and to accept the flags these launches use; it is recorded as the verified
  minimum (R-T7RS3). R-ANJE2 now names the one place its instruction reaches disk: Codex's start hook, with the
  blocked-agent instruction, sits in the profile. R-Q6EV7 and R-75ND8 now name R-T7RS3 among the accepted tracking gaps:
  the approved caveat that a trusted project's configuration can override what the profile carries includes its hooks,
  and the probing answer leaves a home the probe cannot see without the profile; a session whose hooks are overridden or
  never read never reports its conversations to Farhelm.
- 2026-12-13 (R-T7RS3, R-EM332, R-V0VJX, R-Q6EV7): the landing monitor, answering the plan's landing block on the
  maintainer's behalf under the standing delegation for blocks that are not huge, accepted the two cases the home probe
  cannot fix as silent gaps, with no code change. A wrapper that runs Codex in a container or sandbox with its own Codex
  folder answers the probe with a path inside the container; the shim writes the profile at that path on the host, where
  Codex never reads it (or the launch fails when the host cannot write there). Such a wrapper received Farhelm's
  settings on the command line while `-c` carried them, so this is a regression for it, avoidable only by making the
  same folder visible at the same path on the host and inside the container. A custom command launch that sets
  `CODEX_HOME` inline or runs a program not named `codex` that uses another folder is probed as plain `codex`, since
  Farhelm never reads a command's text. Either kind of launch may run without the per-session profile (hooks, effort,
  trust, custom endpoint, and Guarded's settings for later conversations) with no warning; the rules above already
  described both as accepted gaps, and this records the decision they rest on. The alternatives were a warning when a
  Codex session's hooks never report (late, and unable to tell these cases from other hook failures) and keeping `-c`
  for every wrapped and custom launch (the deprecated mechanism the maintainer chose to drop). Source: the second
  2026-12-13 Decisions entry of the `codex-profile-launches` plan, a landing monitor's answer on the maintainer's
  behalf.
- 2026-12-13 (R-T7RS3, R-ANTM3): the maintainer confirmed the Guarded part of the landing monitor's answer above, which
  that delegation could not cover because it weakens an approval and sandbox guarantee: a Guarded session behind a
  wrapper that runs Codex in a container or sandbox with its own Codex folder is Guarded only for the conversation its
  launch opens, which `--approve-for-me` pins, and the conversations after it (`/new`, `/clear`) follow that folder's
  own approval and sandbox settings while Farhelm still shows the session as Guarded. The alternatives were keeping the
  old Guarded flags, `-c approvals_reviewer` included, for every Guarded launch with an agent wrapper (Farhelm cannot
  tell which wrappers run containers), and a launcher warning on every such launch. Source: the maintainer's answer of
  2026-12-13 ("Yes, this is something we accept."), recorded in the third Decisions entry of the same plan (dated
  2026-12-14).
- 2026-12-14 (R-T7RS3, R-EM332, R-VPWKV, R-V0VJX, R-Q6EV7, R-ERPMS): the maintainer confirmed that a Codex launch whose
  home probe gets no usable answer (an error, no answer within the deadline, an unusable reply, no `codexHome`) fails
  visibly through the launch failure sentinel, with an error naming the reason and what to check, and never falls back
  to the login shell's `$CODEX_HOME` or `~/.codex`. This supersedes the fallback clause of the first 2026-12-13 probe
  decision above (profile in the login shell's home, a warning in the session's hook log), and with it the Guarded lapse
  that clause allowed: a wrapper, or a `codex` script on `PATH`, that both points Codex at another folder and does not
  answer the probe no longer starts a session shown as Guarded whose later conversations lack Guarded's settings.
  Launches with nothing for a profile to carry still skip the probe. A launch spec prepared before the probe existed (no
  probe in its profile, which only a development build of this change writes) keeps the login-shell resolution. A
  command launch is still probed as plain `codex` on the session's `PATH` (the plan executor's reading of the decision,
  which covers every launch that runs the probe), so one whose plain `codex` does not answer now fails too. The launch
  module's R-R2YMX and R-JNRYZ and the agent-kind module's R-3E2NR say the same. Source: the maintainer's answer of
  2026-12-13 ("Hard failure. This is obvious to me."), recorded in the fourth Decisions entry of the
  `codex-profile-launches` plan (dated 2026-12-14).
- 2026-12-13 (R-ANTM3, R-QTED7, R-3WWNF, R-6CA7Y, R-T7RS3, R-VPWKV, R-46AQ9): with Codex's `-c` deprecated, the
  maintainer approved Guarded Codex launches using `--approve-for-me` in place of
  `-a on-request -s workspace-write -c approvals_reviewer="auto_review"`. Codex 0.177.1 documents the flag as routing
  approval requests through automatic review in the workspace-write sandbox for the initial conversation only, where the
  old flags applied to the whole Codex process, so a conversation started later in the session (`/new`, `/clear`) could
  fall back to the user's own approval and sandbox settings. In the maintainer's answer of 2026-12-13 to the plan's
  blocked question, the maintainer chose to keep `--approve-for-me`, which pins the conversation the launch opens even
  against a trusted project's settings, and also to write Guarded's settings (`approval_policy = "on-request"`,
  `sandbox_mode = "workspace-write"`, `approvals_reviewer = "auto_review"`, checked to load on Codex 0.177.4) into the
  per-session profile, so later conversations stay Guarded with the same trusted-project precedence caveat every profile
  setting has ("Now that we have the actual mechanism, let's just use it."). R-ANTM3's summary and detail, R-T7RS3,
  R-VPWKV's condition and the agent-kind module's R-46AQ9 say so; a Guarded Codex launch with nothing else to carry now
  writes a profile, and so needs a writable Codex home. Saved commands keep their old flags (but see the 2026-12-14
  entry below for Guarded launches saved before 0.47.0-rc.6), and as with the 2026-12-11 change, on a host that asks
  before YOLO launches an agent's clone or inherited spawn of an older Guarded Codex launch is refused because its
  commands differ from what Farhelm now composes (R-6HYAQ). The maintainer also approved refusing `-p` and `--profile`
  in Codex Custom flags, since Farhelm passes its own per-session profile that way and Codex refuses a second one;
  R-QTED7's summary now also states Grok's existing `--leader`/`--no-leader` refusal. R-3WWNF and R-6CA7Y now say trust
  overrides, because Codex's trust moved from a flag into the per-session profile. Source: PR 2 of the approved
  `codex-profile-launches` plan.
- 2026-12-14 (R-ANTM3, R-46AQ9, R-T7RS3): the maintainer accepted that a Guarded Codex session saved before 0.47.0-rc.6
  (stable v0.46.0 and earlier, and the 0.47 candidates rc.1 to rc.5) gains Codex's automatic reviewer at its next
  Restart or Replace. Its saved command holds `-a on-request -s workspace-write` with no reviewer flag, and the
  supervisor writes Guarded's profile settings, the reviewer included, from the session's recorded permission choice
  without reading the saved command, so from then on the reviewer approves eligible actions Codex used to ask the user
  about, while the session looks as it did. This narrows, for those sessions only, the 2026-12-11 decision that running
  sessions and saved commands keep their old flags. Keeping the old behavior would have needed a new stored marker or an
  exception to never reading the saved command. Sessions saved by 0.47.0-rc.6 already carry the reviewer. R-ANTM3,
  R-T7RS3 and the agent-kind module's R-46AQ9 now say so. Source: the maintainer's answer of 2026-12-14 ("Accept it and
  document it.") to the landing block, recorded in the fifth Decisions entry of the `codex-profile-launches` plan.
- 2026-12-14 (R-T7RS3): the maintainer accepted the race between the home probe and the Codex launch that follows it: a
  wrapper or `codex` script that changes its behavior or `CODEX_HOME` between the two calls can leave the profile in a
  home the launch does not read, and Farhelm adds no defense against it. Source: the maintainer's instruction to the
  landing monitor while the `codex-profile-launches` plan was being built ("an accepted risk"), recorded at its landing.
- 2026-12-17 (R-T7RS3, R-V0VJX, R-VPWKV, R-EM332, R-Q6EV7, R-AHMF8, R-158VX, R-32V9K, R-3E2NR, R-JNRYZ): the maintainer
  decided that a custom command declared as Codex is no longer probed for Codex's home. Since a command's text is never
  read, its probe ran plain `codex` on the session's `PATH`, so a command that runs Codex by full path or through a
  runner such as `npx`, with no plain `codex` there, failed to launch. Its profile now goes into the login shell's
  `$CODEX_HOME` (`$HOME/.codex` when unset or empty), as a profile without a probe always did; an unusable or unwritable
  home still fails the launch, and a missing program inside the command line is Bash's 127 again. This supersedes the
  2026-12-14 hard-failure decision above for command launches only; structured launches are still probed and still fail
  visibly when Codex does not answer. The maintainer accepted the new silent gap this opens: a custom command whose
  `codex` wrapper on `PATH` (or another program or runner) changes `CODEX_HOME` runs without its profile, with no
  warning. A command launch carries no stored selection, so what it loses is the conversation hooks and any custom API
  endpoint (R-V0VJX), never Guarded's settings, effort or workspace trust. The maintainer also confirmed directly the
  two silent gaps the landing monitor accepted on their behalf on 2026-12-13 (a custom command that sets `CODEX_HOME`
  inline or runs another program, and a wrapper that runs Codex in a container or sandbox with its own Codex folder), of
  which only the Guarded sub-case of the container wrapper had been confirmed directly on 2026-12-13. Source: the
  maintainer's planning answers of 2026-12-17 for the `codex-profile-custom-commands` plan ("Option C: Skip probe for
  custom commands"; "Accept & document them; close the revisit TODO").
- 2026-12-13 (R-ATSYP, R-QHC43): the maintainer approved, word for word, in round 3 of planning the
  `acp-supervisor-prompt-queue` plan, moving a directly integrated agent's prompt queue out of the desktop app into one
  queue on the session's host, the place round 2 chose: prompts typed in a connected session go to it at once and
  survive session switches, app restarts, disconnects and supervisor restarts; `Esc` in an empty editor takes the newest
  queued prompt back into the editor instead of dropping it; and `/clear` discards on the host alone, atomically,
  reporting one count once the discard is saved. The details add what the approval asked them to: the queue's bounds,
  Restart starting with an empty queue, and a retracted prompt coming back with its attachments within the attachment
  limit, without overwriting a draft typed meanwhile or opening the slash menu. Beyond the approval, they keep the
  earlier rule's warning for prompts a Restart drops, now naming each prompt the old run still held on the host; source:
  the approved `acp-supervisor-prompt-queue` plan, PR 02. The summary also keeps, after the approved words, main's later
  clause that each press of `Esc` or Ctrl+C does one thing (the 2026-12-12 held-key decision), which the approved
  wording predates; no change of meaning.
- 2026-12-13 (R-QHC43): the maintainer approved, word for word, that the slash-command menu tells Farhelm's built-in
  commands from the agent's by origin, visibly and for screen readers (Farhelm's mark against the session's harness
  mark, quiet section headers, origin labels a long description cannot cut, and an origin prefix in each row's
  accessible name), and that on a name both share, such as `/clear`, Farhelm's built-in always lists first and runs on
  its typed name and Enter, menu open or closed, unless the agent's command was picked, completed or recalled. The
  built-in already had that precedence in code. Before this, an agent advertising `/clear` with Farhelm's own
  description gave two rows identical to the eye and to a screen reader, though one discards the queued prompts and the
  other sends a prompt with the editor's files. The approved summary was written against the rule's text from before the
  `acp-supervisor-prompt-queue` plan rewrote it, so its origin and precedence clauses were put into main's current
  summary unchanged, and the approved detail paragraph was added as written; no change of meaning. The summary's
  navigation and status-line sentences, which an earlier tightening of the rule on main had dropped from the summary
  without moving them to the detail, were restored to the detail from the approved text, also with no change of meaning.
  Source: the maintainer's triage decision of 2026-12-12 on `trailing-clear-identical-agent-row.md` and the planning
  answers of 2026-12-13 for the `direct-agent-slash-menu-origin` plan, carried out in its PR 04.
- 2026-12-17 (R-MS2CB): the maintainer confirmed, word for word, the blocked-agent instruction's fixed framing with a
  clause saying that an explicit request from the user in conversation not to notify, or to ignore Farhelm
  notifications, always overrides it. The confirmation covers the instruction's wording, not R-MS2CB's own prose, which
  states the same override in fewer words. An agent had refused such a request, answering that the instruction came from
  the session's developer configuration and that a chat message could not override it. The clause sits in the framing
  rather than in Farhelm's default "What counts as blocked" wording so that users with their own criteria get it too
  (R-ZVSZZ). Source: the planning answers for the `override-blocked-notify-instruction` plan.
- 2026-12-19 (R-QHC43, R-RXD4A): the maintainer reversed the landing monitor's 2026-12-11 decision to keep a choice only
  for the run and approved the new R-QHC43 paragraph word for word. Either accepted command (`/model` or `/effort`)
  saves the resulting pair for this session across plain Restart, even after a reboot. If Restart or `/clear` cannot
  apply a saved choice, warn and save what the agent kept once setup settles, so the next Restart need not warn again.
  Restart with opens on the launch settings and submitting it clears the pair even for the same launch. The row and
  details bar still describe the launch and the status line shows live settings. Replace, Replace with, Clone,
  `--inherit-agent` and launcher defaults never inherit the switches. Source: the maintainer's planning answers for
  `acp-restart-model-effort`.
- 2026-12-19 (R-J6HT3, R-50J8Y): the maintainer confirmed retiring `muse-spark-1.3-contributor` and suggesting
  `muse-wonder-1.0`, `muse-ember-1.1` and `muse-spark-1.3` without adding the older `muse-ember-1.0` or
  `muse-spark-1.2`. All three offer minimal through xhigh, with max available on Ember, custom IDs and launches without
  a model. The decision is recorded in the `muse-model-catalog` plan.

- 2026-12-21 (R-P2FZ3): in the `antigravity-acp-turn-transcript` plan the maintainer chose to group only consecutive
  successful reads and searches and to keep the user's group fold for surviving calls when a local trim or a reattach
  cuts off the first ones.
- 2026-12-21 (R-P2FZ3): the `antigravity-acp-turn-transcript` plan calls for a single line showing the current operation
  from harness events. The order of precedence is the plan's design.
- 2026-12-21 (R-P2FZ3): `direct-agent-turn-layout` separates exchanges with a tint across each sent prompt. Folded rows
  take one line. Turn dividers are gone and a normal completion leaves only its known duration.
- 2026-12-21 (R-MQKCY, R-P2FZ3): In `direct-agent-voice-prompts`, a recording gets a fold of its own so the generated
  instruction and upload path no longer drown out what the user wrote. The maintainer confirmed that Up still recalls
  only the text. The instruction shows in full if sent again that way.

- 2026-12-21 (R-01MKA): in the `claude-5-6-models` plan the maintainer chose to offer Fable 5.2 alongside Opus 5.6 and
  Sonnet 5.6, keep Fable 5 under Older models and leave Haiku out.
- 2026-12-22 (R-PW8TS): the maintainer asked for tables in direct agent replies to stay in columns at every width, never
  as stacked records, to "let all columns move together for now", and for scrolling past one to "still feel like you're
  scrolling the main view"; copying a table's Markdown was left for later; source: planning conversation for the
  `direct-agent-reply-tables` plan
- 2026-12-22 (R-GXK7M, R-4DGJ9): the maintainer renamed the experimental agent's display name from Antigravity (ACP) to
  Antigravity (Farhelm), so the name says who provides the interface rather than which protocol runs underneath. Only
  the experimental choice carries such a suffix: Codex with Farhelm's interface is to be Codex (Farhelm), and the
  terminal agents keep their names. The selector `antigravity-acp`, saved launches and the ACP behavior did not change.
  Every live rule that used the old name was reworded with it; entries in this file from before the rename keep the old
  name. The experimental notice and the Agent tab's help stopped naming the agent at all; source: TODO "Rename
  Antigravity (ACP) to Antigravity (Farhelm)", `efforts/direct-agent-experience.md` ("What to call the two interfaces")
  and the planning questions of the `rename-antigravity-farhelm` plan
- 2026-12-23 (R-ATSYP, R-P2FZ3): the maintainer chose to give each prompt to a direct agent an ID that the host names in
  its answers, so a refused prompt comes back at once. It used to stay `sending…` until a later prompt or a reconnect,
  and any warning ended `Sending`, because a refusal didn't say which prompt it meant. Source: plan
  `direct-agent-prompt-ids`.
- 2026-12-23 (R-P2FZ3): the maintainer chose to fold everything a direct agent does between two things worth reading
  into one closed row, after an interactive comparison (<https://snippets.scode.org/s/farhelm-work-groups/>). A turn
  with twenty calls had put its answer screens below its question. The row takes the turn's time when it ends, which
  replaces the completion row, and only a turn with neither work nor a reply still gets one (`Turn complete`). This
  supersedes the 2026-12-21 choice to group only consecutive successful reads and searches, which still holds inside an
  open group. Every reply block stays outside, since the protocol has no mark for progress text and guessing from
  wording was rejected. Source: plan `direct-agent-compact-work-groups`.
- 2026-12-23 (R-3WY57): in the same plan the maintainer chose compact times for finished turns (`48s`, `1m 03s`,
  `1h 02m`), since they stand in a line of words. This supersedes the 2026-12-20 choice of `m:ss` for them. Running
  clocks, tools, approval waits and abnormal ends keep it.
- 2026-12-23 (R-Z6HX9): the 2026-12-21 exception for copying a cut folded row now also covers a work group's header,
  which copies its whole summary where a narrow pane shortens it. The hold on a link that a toggle moves covers groups
  of both levels. Both follow from the earlier choices. Source: the same plan.
- 2026-12-23 (R-P2FZ3, R-3WY57): the maintainer chose to put the turn's time right after `Working`, because at the right
  edge of the pinned line it was too easy to miss, and to show the current tool call's own time once it exceeds five
  seconds. Both use unpadded units (`1m 5s`) on that line only. This supersedes the 2026-12-22 placement and, for that
  line, the 2026-12-20 choice of `m:ss`. A breakdown of the turn and a new hover were rejected. Source:
  `efforts/direct-agent-experience.md` ("Elapsed time beside the spinner"), plan `direct-agent-pinned-turn-time`.
- 2026-12-24 (R-PW8TS): the maintainer approved letting later rows refine a table's columns, after three short names had
  settled a column that four long ones then wrapped in, five lines each, beside unused room. The first rows still judge
  what is a date, a list or prose. Letting every maximum take space was rejected: of 1,043 cases compared with a line
  counter it made 29 taller, and the approved three-way choice none. For a selection drag or a link press, the
  maintainer chose to hold the columns of every table in the transcript rather than of the one pressed, while dragging
  or panning a table holds only its own. Source: `efforts/direct-agent-experience.md` ("Adaptive table widths") and the
  planning questions of the `direct-agent-adaptive-table-widths` plan
- 2026-12-24 (R-ERPMS): asked whether one slow or failed thing should be kept from blocking everything around it, the
  maintainer chose "Fix all". For a Codex wrapper that asks for a password while Farhelm asks Codex for its folder, the
  rule and the error now say that it can't, and point to a command launch, which is not asked first. Giving the check
  the terminal was not taken: it needs careful terminal handling, and the user would be asked twice. Source: triage
  outcome `codex-wrapper-prompt-blocks-launch.md`, plan `agents-start-behind-wrappers`.
- 2026-12-24 (R-QTED7): asked whether Farhelm should always use what the user typed last and never take it away, the
  maintainer chose "Fix them all". For the options that Farhelm passes itself, that follows the decision of the same day
  for Claude's `--settings`, "Refuse that flag with an explanation": Codex's `--no-daemon` and
  `--dangerously-bypass-hook-trust` and OMP's `--append-system-prompt` are now refused too. The rule called every option
  Farhelm passes reserved but listed only some; it now says that the list is complete. Joining the user's text and
  Farhelm's into one `--append-system-prompt` was the alternative not taken. Source: triage outcomes
  `omp-custom-system-prompt-overridden.md` and `codex-custom-flags-repeat-farhelm-flags.md`, plan
  `agents-start-behind-wrappers`.
- 2026-12-24 (R-W3WBW, R-Y0FQK): the maintainer decided that an action that fails is reported where the user acted, and
  approved both rules' wording. When saving "don't ask again" fails after an edit took the YOLO question away, the
  launcher now gives the reason. Until then only the host's row in Hosts showed it. Source: triage outcome
  `trailing-failed-retired-yolo-write-silently-dropped.md` and the planning answers for `launcher-environments-explain`.
- 2026-12-24 (R-N40W8): the maintainer decided that a permission question doesn't say when the agent also sent details
  that Farhelm can't show ("No, only write it in the rule"). The product promise now names that accepted gap, which only
  the supervisor's R-2G0T3 did before. The alternative was a line in the question itself. Source: triage outcome
  `trailing-raw-input-approval-spec-conflict.md` and the planning answers for the `rules-terminal-and-agents` plan.
- 2026-12-24 (R-47Y29): the maintainer accepted that the Linux desktop app has none of the Mac app's loopback
  protection: a click on a remote session's loopback link opens that address on the user's own computer, and nothing
  says so. The rules limited the protection to the Mac app without saying what happens elsewhere. The gap lasts until
  tunnels from remote sessions come to Linux. Few people meet it, since that app has no installer. Source: triage
  outcome `trailing-linux-remote-loopback-link-unwarned.md`, plan `rules-terminal-and-agents`.

- 2026-12-24 (R-ATSYP): the maintainer chose one record on the host for messages in the chat view. Ending a turn locally
  gives no assurance that the agent read the message. To bound the record even when an agent takes messages mid-turn and
  hangs, the host refuses new messages at 64 sent without evidence of a read. Source is the `keep-typed-messages` plan.

## Agent CLI

- 2026-09-28 (R-DQY5W): the maintainer confirmed that command lines are not secret from agents under the read-side
  acceptance: an agent may obtain any template's command line and resume command and any readable session's command
  line, until the read side is closed; source: P0645.1
- undated (R-9XRNS): a keyed agent create or clone has been matched on its target by the request as the agent sent it
  since protocol 43; source: I0879.1
- undated (R-53E06, R-A0TVB, R-4DZPF, R-18PXT, R-JWP00, R-WXA72): the old product spec's maintainer-confirmed
  restatements of the environment-agent scope, of the ordinary rules inside an environment and of the always-asking
  new-environment card, its second statement that the agent manual treats fleet metadata as data, its pointer to the
  turned-off agent prompt under session creation, and its acceptance scenario 7 (an agent creates a `jj workspace` and
  spawns a child, which appears after its card is approved) were folded into the rules they restate; their pre-minted
  IDs were never used; source: P0636.1, P0636.3, P0636.5, P0671.1, P0136.5, P0580.1
- 2026-12-23 (R-WFSX2, R-FYR46, R-FP4NW, R-TD0NZ): the maintainer chose to remove session parent tracking rather than
  make it useful, and to keep `farhelm spawn --parent` accepted as a flag that does nothing, so an agent that learned it
  does not break. This replaces the decisions under "Optional parent metadata" confirmed on 2026-09-07. Only
  `farhelm spawn --parent` ever recorded a parent, and only a list filter that no control offered read it; source:
  maintainer decision 2026-12-23, planning of the `remove-session-parent-tracking` plan

retired: R-FYR46

retired: R-FP4NW

retired: R-TD0NZ

retired: R-JA388

retired: R-X339P

retired: R-1P8EC

retired: R-Y90Y9

retired: R-EWDZA

retired: R-A39DB

- 2026-12-08 (R-PQX7A, R-06X43): decided that `farhelm agent clone` of a sandbox or container session starts in the new
  environment's home or its own checkout of the source's repository, and that clone's existing-directory behavior covers
  ordinary hosts only, settling the open question between P0525.5, I0627.3 (the clone targets the source's recipe and
  place with its launch and repository intent) and P0168.9 (clone keeps its existing-directory behavior, unqualified);
  source: resolved on the maintainer's behalf 2026-12-08, at their request, as a question needing no product judgment
- 2026-12-10 (R-8TTK1, R-4R0NA, R-WF3TF, R-ZZXEG): decided that a custom agent registration saved before its ID became a
  built-in agent type's word keeps loading, launching from the app and being editable, while `--agent` with that word
  names the built-in type and the agents listing shows both; R-8TTK1 states the exception and R-4R0NA, R-WF3TF and
  R-ZZXEG point to it; an agent taught to pass such an ID reaches the built-in type (R-ZZXEG's surfaced decision);
  refusing such saved IDs would have stopped the supervisor loading any of that user's sessions; source: answered on the
  maintainer's behalf 2026-12-10 by the plans landing monitor, on a block of the `directly-integrated-harnesses-acp`
  plan
- 2026-12-12 (R-PQBQ7): the maintainer approved showing the full, labelled, escaped conversation ID on every named
  launch approval and preventing windows that cannot show it from approving. The command alone left an Antigravity (ACP)
  start looking like a fresh session even when the first message would go into an existing conversation. The decision
  covers terminal agents too (`agent-launch-and-mode` plan, PR 01); source: maintainer decision 2026-12-12, on the
  planning questions page of the `agent-launch-and-mode` plan
- 2026-12-13 (R-RS4TZ): the maintainer approved completing the list of acting agent verbs that wait for the user's
  approval with `create --recipe` new-environment launches and `farhelm agent host add`, `edit` and `remove`, and adding
  the keyed retry of an approved managed-checkout create, which completes or returns its recorded result without asking
  again while its session exists; source: the maintainer's planning answers of 2026-12-13 for the `spec-text-accuracy`
  plan (triage outcome `trailing-spec-text-product-parts.md`).
- 2026-12-20 (R-43KJ4, R-V6CP2, R-ZZXEG): The maintainer approved the move of the shared lifecycle phase to the
  environment contract and the rename from `tensorlake-changing` to `environment-changing` on the UI channel, in
  diagnostics and in `farhelm agent hosts`. Scripts matching the old state need updating even though discovery stays on
  schema 8.
- 2026-12-22 (R-PQBQ7): the maintainer chose to restore the requirements that a launch card show the agent's choices and
  the full start and resume commands, and that prompt and wrapper approvals show a named conversation's ID. Shortening
  the rule's summary (#5463) had dropped them, though the cards never stopped showing them. The old wording required the
  commands only where the card showed a command instead of an agent. The rule now also says what agents' cards already
  did, which is to show the commands beside the choices, or how the agent resumes over its protocol; source: triage
  outcome `trailing-r-pqbq7-dropped-launch-card-requirements.md`
- 2026-12-24 (R-6DGH0): the maintainer decided "Ignore stray input everywhere" and, for a card that moves while its
  answers are armed, to "Restart the card's existing short pause when it moves". Until then only a change of the waiting
  list or the expanded request paused the answers, so a card that jumped could put another answer under a click on its
  way; source: triage outcome `approval-buttons-shift-without-pause.md`

## Old terminals (tmux)

- undated (R-50DKM, R-5CZA6, R-6A0P2, R-7DM9B, R-8B666, R-CXH62, R-XF4C5): releases from before terminal hosts ran each
  terminal (the agent's and each tab's) in the host's private tmux server, and later releases kept those old terminals
  running beside terminal hosts, with a loud band on such a session and an old-terminal warning asking the user to move
  them; source: P0353.1
- undated (R-9CVRV, R-D9GZB, R-E26TS, R-FHRGM): earlier releases gave a session in which something still ran in an old
  terminal the old-terminal warning, asking for it to be restarted, replaced, stopped or deleted as soon as possible,
  because an upcoming release would forcibly terminate old terminals; that release has shipped; source: P0331.1
- undated (R-V41AF): earlier releases ran sessions in tmux terminals, and an earlier release's Restart could move a
  session out of one into a terminal host, leaving tabs that nothing lists any more. That is why Delete keeps the
  machine-wide sweep for a session restarted at least once; source: P0224.5
- undated (R-01CAY, R-5E7BP, R-NBRP6): earlier releases installed their own tmux build as ~/.local/lib/farhelm/tmux,
  first on the PATH sessions start with, so a `tmux` typed in a session on such a host ran Farhelm's copy; releases
  before 0.18.0 could also put a copy beside `farhelm` in a shared folder such as ~/.local/bin, as 0.18.0's release
  notes said. This is why provisioning's removal step exists; source: P0024.2
- 2026-12-17 (R-01CAY, R-NBRP6, R-5E7BP): every Linux setup and Update stopped removing ~/.local/lib/farhelm/tmux, and
  the rule that left a shared folder's copy alone went with that step, once the upgrade floor reached v0.39.0 (R-Q1FGJ):
  an installation at or above the floor normally ran the step on its update to v0.39.0. Where that removal failed with a
  warning, or never ran, the copy stays in Farhelm's private directory. Where `farhelm` itself lives in that directory
  (the default layout), it comes first on the unit's `PATH` and on the `PATH` a session starts with, so a `tmux` typed
  in a session there still runs that copy until the user deletes it or uninstalls (R-D9RM5 removes it with the
  directory); where the registered binary lives elsewhere, the directory is not on that `PATH`. A copy that an update
  before 0.18.0 put in a shared folder is still left alone, now because nothing looks for it; source: the maintainer's
  planning answers for the `remove-remaining-tmux-remnants` plan.

retired: R-01CAY

retired: R-NBRP6

- 2026-12-17 (R-6A0P2, R-07M6A, R-50DKM, R-8B666, R-5CZA6, R-CXH62, R-7DM9B, R-XF4C5, R-E26TS, R-D9GZB, R-FHRGM,
  R-9CVRV, R-GYJQN): the startup step that ended an earlier release's old terminals, the old-terminal band, warnings and
  notices, and the stored tmux terminal kind were removed once the upgrade floor reached v0.39.0 (R-Q1FGJ), the first
  release that ended old terminals at startup: every installation that can still update has run that step. The
  supervisor database upgrade to schema 42 rewrites any session still recorded as a tmux one to a terminal host with no
  recorded terminal, marking a live one interrupted, so a host where that ending failed shows such a session interrupted
  instead of reaching its old terminal; old-terminal notifications already recorded stay as history; source: the
  maintainer's planning answers for the `remove-remaining-tmux-remnants` plan.

retired: R-6A0P2

retired: R-07M6A

retired: R-50DKM

retired: R-8B666

retired: R-5CZA6

retired: R-CXH62

retired: R-7DM9B

retired: R-XF4C5

retired: R-E26TS

retired: R-D9GZB

retired: R-FHRGM

retired: R-9CVRV

- 2026-12-17 (R-V41AF, R-GVF5A): the maintainer confirmed dropping the machine-wide sweep that Delete kept for a session
  restarted at least once, once the upgrade floor reached v0.39.0 (R-Q1FGJ). The sweep was there for the old tmux tabs
  an earlier Restart left unlisted. v0.39.0's update ended the old tmux terminals (unless that failed) and stopped what
  it could attribute to an old tab, leaving the rest for the session's Delete (R-5CZA6, retired). An agent terminal's
  tab inventory now counts as complete at every launch generation, so an unscoped detached program from such an
  unattributed old tab, in a session not deleted since, can survive Delete on a host with systemd scopes (the accepted
  gap in R-V41AF; a scoped one is still found through the tab units, R-QTPAC). A session with no terminal keeps the
  sweep; source: the maintainer's planning answers for the `remove-remaining-tmux-remnants` plan.

## Retired designs

- 2026-12-24 (R-6MZVY): R-QKS1Y said that a ready announcement batch behind another dialog waits for that dialog to
  close. In the app no dialog holds a batch back. Only the user typing or clicking first does, and the batch then stays
  pending for a later window start or reset, as R-6MZVY (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`) says. The
  maintainer decided to correct contradicting rules, and the plan removed R-QKS1Y rather than reword it, since R-6MZVY
  already says when a batch waits. Source: triage outcome `announcement-wait-rules-contradict.md`, plan
  `rules-terminal-and-agents`.

retired: R-QKS1Y

- undated (R-5HAG9): the old Dioxus UI's terminal island and its JavaScript were removed with that UI; source: I0003.3
- undated (R-7TM3J): the old browser app had a phone-width Templates layout (list or editor, with a back link); it has
  no place in the desktop app, whose window is never that narrow; source: P0129.20
- undated (R-236HN, R-M8TK3, R-Y6P3D): the attention list replaced the required-update banner and the optional-update
  card that earlier releases showed; source: P0303.4
- undated (R-C0PHS, R-DWECQ): an earlier rule asked only the helm displaying the session, which refused every agent in
  an undisplayed session and reported a connected helm as missing; source: P0471.3
- undated (R-5T1E8, R-CR8M2, R-FYSVC, R-JWP00): `farhelm agent prompt` was turned off before it ever shipped; source:
  P0474.3
- undated (R-BA5NJ, R-N1E3P): the CLI selectors `--trust` (create, spawn, template writes), `--profile`, `--profile-id`
  and `farhelm agent restart --mode` were removed in earlier releases; `--trust` is no longer accepted, and the other
  three are refused with a message naming what replaced them; source: P0499.17
- undated (R-1ZSRD, R-6BR2C, R-TS670, R-YMZW6): the earlier experimental containerized-session model, whose supervisor
  stayed outside the container and bind-mounted a host checkout, is retired; its launcher switch and account-selection
  flow are gone; source: P0627.1
- undated (R-GP73S): the host setup and removal confirmation choices and turning the session-confirmation opt-out on
  used to fail silently; they now revert and show an adjacent error; source: P0528.16
- undated (R-84SW3): the session header's Clone, Restart with… and Replace with… returning to Sessions match the old
  app; the interrupted card's Replace with… took the same path there, and the sidebar-and-session-view area applied it
  to the new app on 2026-11-17; source: P0261.5, P0261.4
- undated (R-63H9W): `FARHELM_RELEASE_BASE_URL` was the release mirror setting of the standalone helm, which was
  removed; the installer ignores it because a mirror that was safe for the helm, which verifies signatures, would not be
  safe for the installer's download, which does not; source: P0098.3
- undated (R-3WWNF, R-QGM1Z): agent launches once carried a per-launch workspace trust choice, with a remembered value
  and a trust value saved in recent setups; it was replaced by the destination policy and the per-agent Settings
  switches, and the old values are neither read nor written; source: P0125.39, P0125.41
- undated (R-EFR1A): older installers (the v0.27.0 installer kept as `scripts/fixtures/install-v0.27.0.sh`) staged the
  Terminal link under `.farhelm-link.<pid>` before renaming it into place; the current installer creates the link
  directly, and the name stays reserved; source: P0101.1 for the reservation; the staging and the current installer's
  behavior come from the code (that fixture and the installer), read during the migration

## Migrations

- undated (R-0VDWM): when terminal text size became a helm preference, the old app's per-device size was not carried
  over, so everyone starts at 14 points; source: P0347.8
- undated (R-JM5AR): on upgrading to per-host-entry storage, viewer state (pins, membership, seen, mutes, notification
  marks) the helm could not attribute to one host started fresh; source: P0312.2
- undated (R-6PJ1J, R-78B0E, R-JW1F1, R-MHZA5, R-W7PNN): an upgrade recorded YOLO on saved agent launches with no
  recorded permission mode, and preserved their start and resume commands; source: P0145.3
- undated (R-H7DBX, R-XAK2B, R-XMAS1): at the launch-kinds upgrade, a session created from structured choices became an
  agent launch; its stored commands were Farhelm-composed and never contained a bare `--`, so the upgrade placed
  `{farhelm_args}` exactly where the previous release appended Farhelm's arguments; source: P0455.2
- 2026-10-03 (R-XAK2B): confirmed that every session from before launch kinds that was not created from structured
  choices (one created from a profile or a typed command) stays a legacy session rather than being converted; source:
  P0455.3
- undated (R-TJR3D): profiles were removed outright at the upgrade, built-in and stored alike, with no conversion into
  templates; with them went the remembered default profile and every session's profile snapshot; source: P0456.1
- 2026-10-03 (R-TJR3D): confirmed that downgrading across the profile removal and launch-kinds change is not supported,
  as the release that made the change said in its release notes; source: P0456.2
- undated (R-XY671, R-VQKYV, R-K8HYX, R-BTSG5): the entry-bound session identity migration was accepted as one-way.
  Pins, seen state, notification marks and the shared last selection survived only where migration could attribute their
  old bare ID to one cached entry; unattributable state started fresh. Agent host IDs and the meaning of discovery's
  caller and own-row markers changed with discovery schema version 7. An approval card waiting during the update could
  get no answer. Existing sessions kept running, and supervisors from older releases stayed compatible through their
  normal update path; source: P0711.1
- undated (R-6W088, R-97ZB5, R-E1GAQ, R-EY4Z6, R-FTXSA, R-GFN9V, R-AZYTS, R-K80C8, R-NE68J, R-Q21HW, R-YD6ZS, R-YM73E,
  R-ZZF7A): compatibility breaks were decided in sequence: the required hook `--vendor` discriminator, the spawn
  credential, restart-mode removal, profile removal (sessions JSON envelope v4), launch kinds (v5); asking the user
  before agent actions (protocol 41) retired three more (the YOLO confirmation flags, helm-less `--inherit-agent`, and
  supervisor-reserved `--inherit-agent` keys); source: I0838.14

## Release signing

- undated (R-KP123, R-RKPP6): the key that previous releases were signed with was held as the `MINISIGN_SECRET_KEY`
  repository secret; that secret has been deleted, so no workflow can read it; source: I0802.4

## Release site

- undated (R-H8H0A): releases from the time Farhelm bundled tmux list two more archives in their `SHA256SUMS`,
  `tmux-x86_64-unknown-linux-musl` and `tmux-aarch64-unknown-linux-musl`; the rule keeps them as "some older releases"
  because the frozen text dated them only relative to an unnamed release; source: I0798.1

## Vendor observations

- undated (R-3RSJY): in Claude Code 2.1.310 a native sub-agent completed through `SubagentStop`, while `Stop` carried
  the parent's conversation; the evidence behind subscribing to `Stop` but not `SubagentStop`; source: P0437.9
- undated (R-C9DAM): Claude Code 2.1.296 on Linux passes the entire BROWSER value as an executable name rather than a
  command template; source: P0485.3
- undated (R-5QE7A, R-9V221, R-SQ07F, R-XW9NN): Muse 1.4.14 fires `SessionStart` at the first prompt, with source
  `startup` or `resume`, and a source-less `Stop` at turn end; `/clear` and `/new` change the UUID but defer
  `SessionStart` until the next prompt. In the observed same-process reminder runs, native children emitted marked
  `SubagentStart` and `SubagentStop` events while the subscribed `SessionStart` and `Stop` named the parent; that
  observation does not cover every possible Muse child; source: P0438.3
- undated (R-H80P0): the Muse 1.4.14 hooks printed nothing on the terminal on success or failure, which is why no
  vendor-output exception was documented for Muse; source: P0452.3
- undated (R-3325K, R-4TKCD, R-J9N9H): the first-record (explicit user input) check was verified with Antigravity CLI
  1.5.13; source: P0444.3
- 2026-12-08 (R-GSEYX, R-EJJFQ, R-MM2GQ): with Antigravity CLI 1.5.27, `agy --model gemini-4-neon --effort high` ran
  with no warning, while `Warning: --effort is not supported for the current model. Ignoring the flag.` appeared only
  when `--model` was left out, for two upstream reasons: a startup race in which an internal model lookup gave up before
  sign-in and the model list finished loading (the effort was still applied once the models loaded), and a saved
  Orchestrator model, which rejects `--effort` while its status line can still read `Gemini 4 Neon (High)`. That version
  accepted `gemini-4-neon` (low to xhigh), `gemini-4-carbon` (low to high) and `gemini-4-hydrogen` (low to xhigh), and
  rejected `gemini-4-argon` and `gemini-3.8-flash` as unrecognized; source: planning investigation for the
  `fix-antigravity-effort-flag` plan
- 2026-12-10 (R-7SXR6, R-S4ME6): `agy acp` 1.5.28, driven by hand over ACP, held a prompt open until a command it had
  started in the background ended. A second `session/prompt` sent meanwhile made it answer the first `end_turn` at once
  and handle the second, with the background command still running and its end reported inside the second turn; one sent
  while it was still generating got the same `end_turn` and both requests handled in one continued run. A
  `session/cancel` instead reported the command failed and ended its process. What it does with a prompt while one of
  its permission requests is pending was not probed; source: planning investigation for the
  `antigravity-acp-mid-turn-prompts` plan
- undated (R-X27CD): OMP 18.2.4 persists a new conversation eagerly, so after `/new` the fresh conversation can be
  resumable at once instead of waiting for a first assistant message; source: P0447.7
- undated (R-A4311): the fixed-width 256-byte title slot that the OMP pre-resume check skips was observed in OMP 18.2.4,
  which rewrites it in place; source: I0452.5.
- 2026-12-19 (R-J6HT3, R-50J8Y): the `muse-model-catalog` planning probes found that Muse Code 1.5.1's `/effort` menu
  offered minimal, low, medium, high and xhigh on Wonder 1.0, Ember 1.1 and Spark 1.3, plus max on Ember alone. With
  `--provider meta`, `none` exited with status 2 and the gate for `ultra` was closed. Muse started without warnings or
  errors with `--reasoning-effort max` on Wonder and Spark and with `--model` omitted.

## Rationale, long form

- undated (R-FE45V, R-W0T59, R-WW17C): on supported setups such as btrfs subvolumes (Fedora's default /home), NFS,
  overlayfs and some device-mapper configurations, the device number is assigned when the filesystem is mounted and can
  change across an ordinary reboot or remount while the folder is untouched. A check comparing device numbers would then
  refuse the user's own folder as replaced and permanently break the operation it guards, while inode plus creation time
  still detects a folder actually replaced at the same path; source: P0193.2

- 2026-12-26 (R-TK73X): The maintainer chose readiness as the point at which a Restart has succeeded. A completed replay
  can still leave an unusable session if setup fails. Its warnings have to survive the next replay too. Source: plan
  `chat-reconnect-and-reload-warnings`.

- 2026-12-26 (R-F6ZZ7, R-FMMJV, R-HE8FA, R-HKQQ0, R-P529B) The maintainer chose to ask again when a sandbox or container
  reconnects during a session Delete. The original offer would destroy other sessions even though Farhelm can now ask to
  delete just those selected. Source: triage outcome `bulk-delete-keeps-stale-sandbox-delete.md`.
- 2026-12-26 (R-CR7XB, R-BTHWQ, R-0CP42, R-4B1FS, R-HEN3Y, R-9H18Q, R-3VXG8) The maintainer confirmed that Delete and
  Replace ask even with confirmations skipped while a later chat found after a restore has yet to report. The backup's
  status belongs to an older launch. This extends the decisions of 2026-12-24 and 2026-12-26 to a gap that can clear on
  its own. Source is the TODO entry “Reuse verified post-restore chat agents at startup instead of probing twice and
  keeping stale status.” and plan `post-restore-recovery-follow-ups`.
- 2026-12-26 (R-9BG71, R-SBZ3E) The maintainer confirmed that Restart must check the work of a chat recovered from its
  launch record. A refusal reconnects it so the next attempt can ask. Without that, the user would see unknown again and
  have no way to give consent. Source is the TODO entry “Narrow unreadable past-launches folder failures, recover
  automatically, ask before Restart stops a working recovered chat agent, and tighten the two weak safety tests.” and
  the first default in plan `post-restore-recovery-follow-ups`.
- 2026-12-26 (R-DCCV6, R-9BG71) The maintainer approved a second exception to the healthy-filesystem allowance of
  2026-12-24. An unreadable launch folder at supervisor startup no longer leaves every session unknown until another
  start. Stop now states the existing R-JGQCF guard. When the click showed no tabs, Stop refuses if the supervisor
  cannot tell whether any are open. Source is the TODO entry “Narrow unreadable past-launches folder failures, recover
  automatically, ask before Restart stops a working recovered chat agent, and tighten the two weak safety tests.” and
  plan `post-restore-recovery-follow-ups`.

- 2026-12-27 (R-X7A0R, R-Q52B9) The maintainer reversed the 2026-12-24 choice of a trailing `· exp` on the prompt strip.
  Beside the context meter it looked like another measurement. The Agent tab chip and first transcript notice remain.
  See “Remove the experimental mark from the prompt strip” in `efforts/direct-agent-experience.md`.
- 2026-12-27 (R-H7VBZ, R-QHC43) Codex 0.180.0 applied two switches without sending a settings update on the stable API.
  A metadata read showed each new pair. The maintainer chose to check on acceptance and retry once at completion for a
  possibly stale answer. A waiting new turn gets a two-second limit. Escape can't cancel the check, so a refused clear
  asks the user to wait. See “Codex model switches and startup notices” in `efforts/direct-agent-experience.md`.
- 2026-12-27 (R-QHC43, R-Q52B9, R-H7VBZ) The separate next-turn line left the previous model where the user looked for
  the new one. Show the pick there immediately, with a quiet qualifier where needed. The menu distinguishes it from the
  settings Codex has confirmed. See “Codex model switches and startup notices” in `efforts/direct-agent-experience.md`.
- 2026-12-27 (R-PGWZB, R-FSQB0, R-MQKCY, R-ATSYP) The maintainer asked for Up to restore each message with its own files
  and recordings, including files alone. This supersedes the 2026-12-21 decision to recall only text and the 2026-12-24
  exclusion of file-only messages. A visible chip distinguishes one from an empty editor. An upload started on the draft
  still belongs to that draft while the user recalls another message. Keep the existing limits on what survives and the
  separate Copy offer after a host reboot. See plan `recall-prompt-attachments`.
- 2026-12-27 (R-QHC43, R-F20D9) Different agents can run the same model. The launch identifies the session's agent even
  before settings arrive, so the maintainer chose to give its name the emphasis the model used to have. A picked
  command's pill still names the command's owner. See B2 under “Harness identity in the prompt strip” in
  `efforts/direct-agent-experience.md`.
- 2026-12-28 (R-QHC43, R-F20D9, R-H7VBZ) In `prompt-setting-help` the maintainer chose to let users change Model and
  Effort where they see them. This supersedes the display-only strip. The settings share one Tab stop. The agent name
  and mark still take no input. During work, “Next turn” belongs beside each value known to have changed. A single
  status still describes the pair when the host cannot say which value changed.
- 2026-12-28 (R-K6457) The maintainer chose to qualify Linux manual removal advice because an installer filename alone
  cannot establish ownership. A user may already have a backup directory named `.farhelm.old`.
- 2026-12-28 (R-S2GM6, R-D9RM5) The maintainer chose to check that a hook folder is a real directory before recommending
  deletion. A user file or symlink can occupy the same path.
- 2026-12-28 (R-99RQA) The maintainer chose to have users check the Mac app after rebooting because the named path can
  now hold something else. On 2026-12-29 the maintainer confirmed the same check for both uninstall lock refusals and
  the installer.
- 2026-12-30 (R-99RQA) The maintainer confirmed the check also applies when the installer refuses an update because the
  installation is too old or its version record is missing or unreadable. Another app can take the same path during
  reboot even if the installer checked ownership earlier.
- 2026-12-29 (R-Z6HX9) A reply's age used to end up in a pasted command. Leaving it out is the second exception to the
  maintainer's 2026-12-08 approval of WYSIWYG copy, alongside the 2026-12-21 exception for folded rows. Copies still
  include tool and turn times, approval waits and the age of a settled form. See `copied-reply-carries-its-age` in the
  `chat-transcript-ergonomics` plan.
- 2026-12-30 (R-ATSYP) The isolated Claude Code 2.1.354 run showed a background Bash command still responding after the
  turn was cancelled. Escape asks Claude to interrupt. Stop ends the session.
- 2026-12-30 (R-FEC0R) The maintainer required Claude (Farhelm) to stay in the approved folder through launch, including
  when the user starts it directly. The launcher can show the host's resolved path before the user confirms. A later
  lookup may refuse that destination but can't substitute another one.
- 2026-12-30 (R-85GG7, R-Z6HX9, R-PW8TS) In `transcript-text-selection` the maintainer chose to copy the highlighted
  span. Selecting a few words in a wrapped reply had copied the whole paragraph. This supersedes the 2026-12-21 and
  2026-12-26 exceptions for clipped folded lines and the 2026-12-29 inclusion of separate tool and turn times, approval
  waits and settled form ages. Keep reply ages out too. The 2026-12-23 exception for the outer work-group heading
  stands. Its counts and any time in the summary itself still copy together, even where the heading has to fit in less
  space. A selection across table cells follows reading order and takes only the selected parts at either end.
- 2026-12-31 (R-T6SEX, R-QJK5S) In the marked-session review the maintainer accepted disabling Restart/Replace while
  every eligible session is already starting. A second press could otherwise appear to do nothing. When another mark is
  free, the press still skips the sessions already starting.
- 2026-12-28 (R-P2FZ3, R-ZE9PQ) A random nickname hid the task name the parent had chosen. The maintainer chose the task
  path without its leading `/root/`, keeping nested names so `ui/review` and `host/review` stay distinct, with the
  nickname while no path is known, and the assignment on hover. See “Pinned subagents without child history” in
  `efforts/direct-agent-experience.md` and plan `codex-child-names`.
- 2026-12-31 (R-ATSYP, R-H7VBZ) The maintainer settled these with the mock in plan `prompt-pickup-status`. A message
  sent to Codex during a turn stays dim at the end of the conversation until Codex adds it there. Showing it in the
  conversation once Codex had accepted it looked as if Codex had read it, although Codex can hold it through a long step
  and drop it on an interrupt.
- 2026-12-31 (R-P2FZ3) In plan `prompt-pickup-status` the maintainer chose to say in the conversation when a Claude hook
  blocked a prompt, with the hook's reason. Until then such a prompt just went nowhere. The maintainer accepted that a
  reason is cut after 300 characters with no way to see the rest.
- 2026-12-31 (R-ATSYP, R-P2FZ3, R-3WY57) In plan `prompt-pickup-status` the maintainer settled the words under a message
  and when each goes: `Waiting for the current step` until Codex adds it, `Waiting for the turn to end` until the turn
  ends, `Not picked up yet` until Claude shows a sign of reading it, and `Sent, can't confirm pickup` until later output
  from Antigravity proves the read. They start after 3 seconds, `Not picked up yet` after 10, so an ordinary send shows
  nothing. The maintainer dropped the warning that Farhelm added to the conversation after a minute, since a slow start
  isn't a failure. The maintainer also chose `Waiting for Claude` on the activity line until that sign.
