# Make a direct agent turn easy to follow

Status: open

When I return to a session, I want to see what the agent is doing, who needs me and how long I've been waiting. Start
with Antigravity (ACP). Once the basic experience works there, add direct Codex support to the same surface. Keep the
existing terminal modes available. Once [direct Claude](#direct-claude-design) lands, implement
[text selection](#select-text-in-the-transcript) next, ahead of conversation history. Build history for Codex, Claude
and Antigravity together. Child conversation history stays out of scope.

**[Keep the conversation when the live view fills up](#conversation-history-milestones).**

**2026-12-28.** A single prompt can produce enough command output to push the prompt and the first replies out of view.
I want to scroll back to the start even after switching sessions or reopening the app. Keep structured history in SQLite
on the session's supervisor, including while the desktop is away. Keep the user's messages and the agent's replies until
the user clears or deletes the conversation. A limit on what we load at once must never erase messages.

Open quickly on recent messages. Load older pages as I scroll up and keep my place while replies arrive. Give the
conversation priority over bulky tool output. Keep enough to tell what ran and how it ended. Load saved details on
expansion and distinguish details we no longer keep from ones we haven't loaded yet. Settle tool retention, deletion,
privacy and upgrade behavior in planning. Leave independent Up-arrow recall for separate work.

Give the conversation an identity independent of any one harness session. Keep who said what, in order, across changes
of the underlying session. We may eventually want an always-on helm to keep a copy so a new agent on another host can
pick up the conversation even if the original host is gone. That would require a helm that can run with the laptop
closed. Preserve that option without building replication, host moves, context reconstruction or workspace recovery now.
For now, losing the supervisor's disk can still lose the history.

**2026-12-24.** The maintainer considers the combined Mac walkthrough done. This settles the earlier requests below to
wait for a visual review before planning Codex. Start with the
[Codex implementation sequence](#codex-implementation-sequence). Keep the comparisons and regression checks for each
change.

**Resumed 2026-12-22 for [compact work groups](#compact-work-groups).** Use the
[approved work group mockup](https://snippets.scode.org/s/farhelm-work-groups/) as the authority for that interaction.
Apply the later [pinned timing decision](#elapsed-time-beside-the-spinner) to the activity line.

Use the [approved question design](#answer-questions-in-the-farhelm-interface) for structured questions before Codex.
Use the [approved prompt](#bottom-aligned-conversation-and-compact-prompt) for transcript placement and editor chrome.
For the rest of the pane use [the animated turn](https://snippets.scode.org/s/agent-turn/) as the visual target. The
decisions here take precedence over the demo. Keep pinned children deferred on Antigravity and omit child history. The
recording, example agents and timings are illustrative.

## Restart after losing the transcript

**2026-12-29.** After a host reboot on 0.48.2, Antigravity reopened the original conversation and answered new prompts.
Farhelm showed only the new messages. The stored ID survived, but the running host that held Farhelm's transcript did
not. Farhelm asked to continue without replay even though Antigravity offered to load history. A correct answer about
yesterday's work doesn't demonstrate that the user can still read yesterday's messages.

Recover what Antigravity can replay when Restart has no transcript to show. Keep the fast path when Farhelm still has
the conversation on screen or in memory. Use the same saved ID and the existing replay handling. Never resend a prompt
to reconstruct history. Treat replayed requests as historical. Keep genuine delivery warnings and pending input
separate. A successful load does not prove every earlier message survived.

This is a targeted repair ahead of the shared history milestones. It does not depend on Claude delivery or move the
start of SQLite work. Keep the existing view limits and separate prompt recall policy. At plan review, record what
Antigravity actually returned, what was missing and how failures appeared. When saved history arrives, reconcile it with
agent replay before displaying either twice.

## Select text in the transcript

**2026-12-29.** I tried to copy a few words of an agent's reply and got the whole paragraph. A drag in a Markdown table
picks up the whole row too.

**2026-12-30.** Plan prose and tables together against the Claude Code drafts. Wait for that stack to land before
scheduling execution. Recheck the shared transcript against what landed so the same gestures work in Antigravity, Codex
and Claude Code.

| Gesture                   | Expected result                                                                                                 |
| ------------------------- | --------------------------------------------------------------------------------------------------------------- |
| Drag across a few words   | Highlight and copy exactly the characters between the two ends of the drag, in either direction.                |
| Drag across wrapped lines | Keep the text continuous. Wrapping to fit the pane adds no line breaks to the copy.                             |
| Drag between paragraphs   | Take the selected part of the first and last paragraphs and everything between them. Keep the paragraph breaks. |
| Drag inside a table cell  | Select text just as in a paragraph.                                                                             |
| Drag across cells         | Keep partial selections at the ends. Separate cells with tabs and rows with newlines. Omit layout padding.      |
| Double-click a word       | Select the word.                                                                                                |
| Triple-click              | Select the logical line or paragraph, even when it wraps.                                                       |
| Release a drag            | Copy the selection to the system clipboard immediately. Keep it highlighted so Copy works again.                |
| Choose Copy table         | Keep copying the complete table with its headings, regardless of the selection.                                 |

The highlight and the paste should agree. Copy the displayed words without Markdown markers, hidden link destinations or
reply ages. Preserve the [reply timestamp fix](https://github.com/scode/farhelm/pull/7299/changes). A normal click still
follows the usual link rules. Dragging from, across or onto a link never opens it.

Keep a selection on the same text as the pane resizes or the agent appends output. Check wide characters, combining
marks, changes of style within a word and horizontally scrolled tables. If the selected text is replaced, never copy a
stale selection.

**2026-12-30 choices.** Double-click either half of `feature-sized` to select the whole word. Triple-click in a table to
select the cell. In a folded command, select just the visible text you drag across. Leave out anything cut off by the
edge of the pane. The counts in a work-group heading still copy as one complete summary. Omit separate status and time
labels everywhere, including on answered forms.

## Context after compaction

**2026-12-31.** When I finish compacting, I want to know how much room I have before I decide what to send. Show the new
estimate in the existing meter without asking the model anything else. Compaction itself may use the model. Keep the
conversation, its history and the draft. Never infer a reduction from the transcript or sum the session's billable
tokens.

Probes with synthetic text, independent of any user session, found three different answers. Recheck the supported
interfaces when implementing.

- **Antigravity ACP 1.6.7.** The reading was 144,731 tokens before compaction. Both the final usage update and a
  subsequent `/usage` said 146,577, exactly the summarization call's total. The next ordinary prompt showed 57,977. The
  [ACP usage command](https://antigravity.google/docs/ide/extensions/acp/) costs no model turn but supplied no fresh
  reading. It returned formatted text and no usage event. Keep the existing ACP behavior. Revisit when ACP supplies a
  structured post-compaction count. Never silently send a prompt or parse the report.
- **Codex app-server 0.180.0.** [Manual compaction](https://developers.openai.com/codex/app-server/) returns an empty
  acknowledgment. Between start and completion of the compaction item the same turn reported 34,498 of 258,400 with zero
  input and output. This is an estimate. The next actual call used 36,274. Farhelm currently discards that shape because
  a synthetic window fill can also lack a breakdown. Keep the distinction. See
  [Codex's recomputation](https://github.com/openai/codex/blob/rust-v0.180.0/codex-rs/core/src/compact.rs#L478) and
  [usage estimate](https://github.com/openai/codex/blob/rust-v0.180.0/codex-rs/core/src/session/mod.rs#L6454-L6478).
- **Claude Code 2.1.358 with TypeScript SDK 0.3.358.** A literal prompt containing `/compact` elicited an ordinary
  answer. Dispatching the advertised built-in instead produced a manual boundary and a success result with zero normal
  turns. The boundary said 1,383 tokens after compaction. The
  [SDK summary](https://code.claude.com/docs/en/agent-sdk/typescript) measured 8,743 of 400,000 immediately, compared
  with 40,877 before and 8,725 on the next turn. Use the SDK's estimate and its effective window, which can be smaller
  than the model maximum. Never present the checkpoint length as the whole context.

## Has the agent picked up my message

**2026-12-31.** After I send a message to a busy agent I can't tell whether it got the message or is still waiting for a
tool call or the turn. Use [Prompt pickup](https://snippets.scode.org/s/farhelm-prompt-pickup/) for planning, execution
and review. Pin `scode/snippets` at `80a0645da9cfaf3de55138e1fcc2ee305bc4adfe`,
`snippets/farhelm-prompt-pickup/{index.html,demo.js}`. The look is part of being done. Compare the real app with it
frame by frame before delivery. The player, captions, speeds and sample text are only there to show it.

A quiet line under the message says what it waits for and goes away when the wait ends.

- **Codex, during a turn:** `Waiting for the current step · 12s`. The message stays dim at the end until Codex adds it
  to the conversation, then moves to its place there. Accepting a message isn't reading it. Released Codex reports the
  moment it adds one.
- **Claude, during a turn:** `Waiting for the turn to end · 12s`. Claude gets the message when the turn ends.
- **Claude, given a prompt but not started:** `Not picked up yet · 1m 20s`, and `Waiting for Claude` in place of
  `Working` above the prompt. This replaces the warning Farhelm added to the conversation after a minute. A slow start
  isn't a failure.
- **Antigravity, during a turn:** `Sent, can't confirm pickup`. It doesn't report reads, so there is no time to show.

The lines start after 3 seconds, or 10 for `Not picked up yet`, so a quick pickup shows nothing. When a Claude hook
blocks a prompt, say `Blocked by a Claude hook` with its reason right under the prompt and leave it there. Today the
turn just ends. Cut a long reason after 300 characters.

If a turn is stopped before Codex adds an accepted message, Codex drops it. Say that Codex may not have got it and keep
the text under Up. Today it looks sent. Never resend anything. No settings, sounds or new history for any of this.

At plan review check the look against the mock, whether the delays feel right in daily use and whether the Antigravity
line says enough to be worth showing.

## Conversation history milestones

**2026-12-28.** The maintainer chose SQLite on the supervisor. After the text selection work, refresh the first
milestone against the shared code for Codex, Claude and Antigravity and schedule only that milestone. Each milestone is
a separate plan that leaves Farhelm working. After each landing, pause for review, ask what we learned and adjust the
remaining outline with the maintainer. The estimates include tests and specification changes. Expect roughly 14–19 PRs
through milestone 8. Later steps are provisional.

The [Claude host study](#investigation-for-claude-host-proof) tested a replacement client with the same live agent. It
did not prove recovery after losing that agent or enable direct Claude. In scripted tests identical prompts had distinct
IDs. One result can name several prompts or none. Keep delivery uncertainty explicit. Only the live agent can establish
that a question still needs an answer. Never restore that authority from saved conversation rows.

1. **Keep messages ahead of tool details (2 PRs, medium risk).** When an attachment would lose older messages, shorten
   older finished tool results first. Apply the same priority to the supervisor's retained transcript. Keep useful
   descriptions, paths, outcome, exit code and edit totals where available. Mark omitted details. Preserve
   relationships, timing, warnings and grouped activity. Reuse these summaries later. Test reconnecting after a single
   prompt with 14 replies, 142 commands and 37 file changes. Check the first prompt and early replies. The desktop still
   has its own limit and reboot still loses the transcript. Reassess if this needs more than two PRs.
2. **Define and store the record (2–3 PRs, medium).** Give each conversation a stable Farhelm identity and distinguish
   the agent runs within it. Record authors, order, timestamps, revisions, compact tool summaries, interruptions and
   gaps. Use a storage format independent of the live protocol and record why detail is missing. Test SQLite upgrades,
   indexed reads in both directions, writes and deletion against temporary databases. Decide database placement and
   privacy rules before production capture. Keep reads independent of a live agent.
3. **Capture through crashes (2–3 PRs, high).** Exercise capture before trimming, still off in production. Include
   progress and final replies. Keep provisional Codex answers off disk until settled. Never save withdrawn text. Save
   before acknowledging the corresponding host checkpoint. Replay must neither duplicate nor overwrite unrelated work.
   Keep original times. Use journal positions and separate identities after gaps where IDs could repeat. When the agent
   outlives a missing supervisor and output overflows the buffer, leave a permanent visible gap for anything
   unrecoverable. Warn if saving fails and let the agent continue. Test actual supervisor replacement for all three
   harnesses, crashing before and after checkpoint handoff. Preserve rows already saved beyond the last checkpoint if
   replay is incomplete.
4. **Settle lifecycle and deletion (2 PRs, high).** Keep recording off until erasure is safe. Preserve history on Stop,
   Restart and reboot. Reconcile provider replay without duplicating messages or matching by text. Delete and Replace
   remove associated history. A successful Farhelm clear starts fresh and erases the old conversation. A failed one
   preserves it. Finish interrupted deletion before serving history. Revisit the warning before Replace discards saved
   history the user cannot read after a reboot. Defer reading without Restart.
5. **Enable saving (1–2 PRs, medium-high).** Disclose local persistence, turn on messages and compact tool summaries,
   and seed existing sessions only from what survives. Carry earlier omissions across Restart. Mark missing portions.
   Revisit the current memory-only rules before enabling persistence. Restore the recent view after a successful
   Restart, including after reboot. Keep the recovery card until then. Explain which older details were never saved.
   Check disk growth, upgrade behavior and write failures in practice.
6. **Load earlier messages (2–3 PRs, medium-high).** Load pages on request. At the desktop limit, make room at the newer
   end before inserting older rows. Offer a return to the latest view. Join saved pages to the live view in order
   without overlap, stale replies after a switch or clear, or reactivating old controls. Hold the reader's place.
   Distinguish more saved history, retryable errors and permanent loss. Check the original single-turn case end to end.
7. **Navigate in bounded memory (2 PRs, high).** Move the loaded window in either direction. Reach the first prompt and
   return to the latest reply while work continues. Stress selection, variable heights, tables, folds, page boundaries
   and readers who stay put while new messages arrive.
8. **Load automatically (1–2 PRs, medium).** Fetch near either edge without jumps or repeated requests. Keep manual
   retry. Test oversized items, slow connections and memory with five recently active sessions. This completes the core
   experience.
9. **Retain selected tool details (conditional, 2–4 PRs, medium-high).** Decide which output and diffs justify the
   privacy and disk cost, quotas and expiration after using the preceding milestones. Fetch on expansion. Keep summaries
   and distinguish unloaded, expired and never saved details.

10. **Revisit reading-place and fold retention beyond five conversations (follow-up after SQLite history).** Added
    2026-12-29 while planning `chat-transcript-ergonomics`: keeping reading position and expanded work only for the 5
    most recent conversations is acceptable for now, not long-term. Once the SQLite conversation-history milestones
    above land, revisit retaining scroll position and fold state across more sessions so switching back to older
    conversations does not reset them.

Leave separate prompt recall, browsing without Restart, helm replication, moving hosts, workspace recovery and
reconstructing agent context outside this sequence. Keep ordinary terminals unchanged.

### Decisions for the first history plan

The user returned to a chat and could only see replies six onward. The original prompt was also missing from Up-arrow
recall. A large volume of tool output could explain the cutoff, but we did not measure the exact point of loss. Build
the single-turn example above with synthetic data. Show the old cutoff and prove the prompt and all 14 replies survive
in order when the conversation and summaries fit. A separate recall feature can later address prompts that still fall
outside the loaded history.

- First change only the copy sent on reconnect. Then change what the supervisor keeps. Shortening the latter permanently
  loses detail even if a later viewer has more room. Keep the existing limits. Test the 1 MiB attachment and 2 MiB
  supervisor limits separately. An open desktop can still trim independently until the paging work.
- At both limits, protect up to **64 KiB total** of the newest finished tool output, even if fewer older messages fit. A
  recent failure should still have an explanation. Count only bytes actually used. Shorten older finished calls first,
  only to save a prompt, reply, answered form, warning or gap. Extra tool rows alone don't justify a cut. Keep full
  details when they fit. Keep the existing fallback when event counts or even the summaries exceed the limit.
- Mark shortened output on that call. Show missing history only for actual event loss. Leave running or ambiguous calls,
  questions and approval actions alone. Keep the ordered tail and required startup notices. Preserve replacement and
  withdrawal behavior, including repeated call IDs after Restart. Never resurrect a withheld answer.
- A restored edit with unknown original line counts stays intact. Emptying it could make a real change look like
  `+0 −0`. Check fresh and restored edits, a second restore, bodyless finishes and failed commands in the actual viewer.
  Check that streaming into a full transcript doesn't scan or copy the whole conversation for each fragment.
- The maintainer chose Opus High for the implementation review and no separate release highlight for this milestone.
  Keep the ordinary changelog entry. Recheck the current contracts and the new Claude driver during planning. No SQLite
  writes, new protocol, desktop redesign or paging in this first step.

## Warnings about unfinished messages

If Farhelm names a session when I try to quit, close the main window or restart for an update, I should be able to open
that session and find the work I stand to lose. Apply the same test to the text a replacement would strand, including
Replace with and marked sessions. Keep independent warnings about replacing the session itself.

For example, type a draft, press Up and send an earlier prompt instead. Once the send succeeds, an empty editor and no
recovery notice should mean I can leave. Keep the displaced draft available through Up while the session is open.
History alone should never force a confirmation. A real draft in another session, a minimized partial answer or a
message the session still offers to recover can still need protection.

At review, check both directions. Can I find the reason for every warning by visiting the named session? Does a real
loss still get caught if I switched away, filtered the list or opened the confirmation before the draft changed? Stop at
the desktop warning policy. Leave persistence and the history controls alone.

## Reading a busy session

Keep reply bullets aligned. Inset the work between replies by four terminal cells, including the disclosure and
everything it opens. Give the space back in narrow panes. This supersedes only horizontal placement in the compact work
groups mockup. Check whether that alone makes it easy to scan several successive replies before changing the wording,
colors or spacing.

Codex sends usage updates that Farhelm currently discards. Use the existing meter for the latest call's reported total
divided by the window in the same report. Include instructions. The percentage estimates context used and doesn't
predict compaction. Keep it across supervisor updates when it fits. Leave it blank without reliable evidence for this
conversation and model. Reassess how often ordinary turns supply usable counts before adding another source.

## What to call the two interfaces

Use **Farhelm interface** when Farhelm draws the conversation and provides the editor. Use **terminal interface** when
the agent runs its own UI in a terminal. Where the context already says Interface, the short labels are **Farhelm** and
**Terminal**. The distinction is who provides the interface. It applies equally to ACP and an agent-specific SDK. Keep
“direct agent” as engineering terminology.

While the Farhelm interface is experimental, distinguish only that choice. Rename **Antigravity (ACP)** to **Antigravity
(Farhelm)** as a standalone change. Introduce **Codex (Farhelm)** with Codex support. Leave the existing terminal
choices named as they are. For example, the launcher would offer **Codex** and **Codex (Farhelm)** side by side. Keep
the experimental indication visible.

Defer a general terminology pass until the Farhelm interface leaves experimental status. Revisit where to show
**Terminal** then. This decision leaves defaults, CLI selectors and saved launches alone.

## Open a web link from its label

In a remote Codex session the agent gave me a Markdown link labelled “Open the TODO planning picker”. I had to click to
expand the line, find the address and then Cmd-click that. In the Farhelm interface the desktop already has both
strings. Let me point at the label, check the destination and Cmd-click there. Keep the reply compact. Apply this
equally to Antigravity and Codex, without special treatment for pickers, instructions to the model or changes to the
wire, terminal interface or tunnel service.

### Interaction

Use `[Open the picker](http://127.0.0.1:5173/example/)` in the Mac app connected to a remote Linux host as the
acceptance example. Only the blue label occupies transcript space. Hover doesn't change layout or add a Tab stop. It
underlines the label, shows the pointing hand and presents the actual host, port and full browser destination beside the
pointer. Include the existing warnings when the text suggests another destination. On Mac for remote loopback include
the session host, tunnel hint and local alternative. Never fetch a preview or visit the URL on hover. Opening the picker
can consume a single-use link.

| Gesture on a qualifying label            | Result                                                                                             |
| ---------------------------------------- | -------------------------------------------------------------------------------------------------- |
| Plain click after disclosure             | Open the disclosed address in the local browser, including loopback on this Mac.                   |
| Click before the preview appears         | Show the address next to that one label. The user can then click the address.                      |
| Mac Cmd-click alone on remote loopback   | Ask for first-tunnel consent when needed, then open through the session tunnel. No local fallback. |
| Other primary clicks                     | Follow printed URL routing on that platform. Shift alone has no special meaning.                   |
| Right-click, including Mac Control-click | Show destination and link actions. The press itself never navigates, copies or toggles the row.    |
| Drag from or across a label              | Select as today. No opening, expansion or menu on primary release.                                 |

There is no timer. In “Open the picker or read the docs”, clicking the picker before the preview appears reveals only
the picker's address, even if both labels point to the same place. Never open later on that click. Once the preview is
visible, a single Cmd-click on the label suffices. Pressing or releasing Cmd during a click that would switch between
opening locally and tunnelling cancels the click.

Keep the label's destination available to assistive technology even when the hover is absent. Ordinary selection and
Copy table still copy displayed text. A hover or menu never adds a URL to the copied row. An explicit **Copy link**
copies just the complete serialized browser URL via the tracked clipboard writer, even in the warned case below. No
Markdown wrapper, tunnel rewrite or automatic copy. Keep these URLs out of telemetry, diagnostics, durable menu state
and real fixtures.

### Boundaries and implementation

Plan one desktop change in two ordered, independently testable PRs. Neither depends on the prompt strip. Include the
relevant spec summaries, detail, enforcement references, module docs and change history with each behavior change.

**1. Hover and primary action.** Amend `CONTRACT/direct-agents.md` (R-Z6HX9) and the GUI direct agent contract
(R-99F5K). They currently require even a modified click to expand a differing label and allow ordinary printed web
addresses to open without disclosure. Limit the new exception to validated Markdown web labels. Carry over R-EAST9,
R-47Y29, R-Z0J91 and the destination visibility and warning rules in `CONTRACT/terminal-links.md`. Keep PTY settings and
OSC behavior unchanged.

- Keep the existing simple inline parser in `direct_agent/transcript.rs`. In `view.rs` and `links.rs::linked` use the
  span's target and the painted label's range. Classify once for prose and cells. Require one complete printed HTTP(S)
  match spanning the entire destination and `web_target(raw, true)`. Check the original bytes before normalization.
  Preserve host escaping and isolation, plain stretches, adjacency to escapes, literal/unfinished syntax, pipe
  boundaries, row and cell budgets, excerpt and clipping checks. Account for hidden target bytes in bounded recognition
  work. Charge each hidden target once against the 8192 UTF-16 unit row budget. Decline competing URL or path matches
  that cross the label boundary (e.g. `[https://example.org](https://example.net).invalid/path`). Never extract a
  smaller URL from a refused destination or scan the label for a second action. Never cross a cell or concatenate two
  spans into a destination.
- A literal URL or a label identical to its URL keeps printed behavior. A non-web or ineligible differing label,
  shortened path, or label whose text itself needs shortening keeps its existing reveal rules. Never launch `file://` or
  custom schemes. A cut-off table hit stays inert. Keep the existing safe handling of an expanded non-web target. On
  mixed lines expand only the disclosure controls' targets. Qualifying web labels stay compact and live even then.
  Separate accessible expansion from visible expansion in `markdown_line` and its caller. Keep the full spoken target
  once. Check fold keys, cell measurement, hit offsets, selection and copying against the actual visible spelling.
- Distinguish a labelled web hit from both `LinkTarget::Label` (toggle) and printed web text. Carry the exact raw URL
  and displayed claim, not just a normalized address. Share the grid model's `link_disclosure.rs` warning calculation
  with a bounded single-label entry point. `LinkDisclosure::printed` deliberately skips warnings. Reuse address
  comparison, disguised text, userinfo, incomplete evidence and differing-middle presentation. Don't fabricate terminal
  cells. Keep the original link occurrence distinct from duplicates, including when identical words now point elsewhere.
  Do the expensive disclosure work on hover, never for every row per frame.
- Extend `TranscriptLinks` hover, tunnel lookup, `place_disclosure` and `DisclosureView` to require this panel even for
  ordinary external and local links with no tunnel hint. Close **both** printed-address shortcuts in `click_visibility`
  and `pressed` for this case. In `capture_press` save the occurrence, route and last fully presented, uncovered
  disclosure generation before layer dismissal. A scheduled paint doesn't count. Only the first click in a series can
  act. Distinguish a valid hit with no preview yet (including a pending Mac locality check) from a stale or blocked
  gesture. The former reveals on matching release even if the preview arrived meanwhile. Neither can open. Respect
  Escape, cover, holdback and lookup failure. If the panel cannot fit, offer the inline address on a deliberate click
  and the warned menu copy below. Keep the Mac loopback refusal explanation alongside any such reveal, including while
  Farhelm is checking where the session runs. Showing an address never authorizes opening it.
- Return distinct reveal, handled and cancelled outcomes from `released`. Consume the gesture once, including the
  subsequent row click. Don't call `toggle_line` for a web reveal. Its source-text key would expand unrelated links and
  duplicate rows. Keep a transient reveal per occurrence in the view, keyed by full session, reply item, logical line or
  table row and cell, and source span. Check the original spelling and target on refresh. Drop it on replacement,
  withdrawal, eviction from the transcript or reset. Invalidate the affected sentence, metrics, table layout, selection
  and hits together, preserving the scroll anchor. Use `line_toggled` to prevent the new address taking the same click.
  Render it once with the existing printed-address checks and copy it only as displayed. Keep the label live. A second
  reveal is idempotent.
- On release revalidate the same live session, occurrence, label, raw target, geometry, route and disclosure generation
  against the drawn hit. Don't require an intentionally dismissed popover to still exist. Cancel stale presses, drags
  and repeat clicks. Hold until pointer movement after a toggle, drawer change, table pan, layout change or sticky
  header substitution. Invalidate stale presses and disclosures on reuse. Recompute hover under a resting pointer on
  ordinary vertical scroll, output following and gap changes. Unrelated updates elsewhere shouldn't cancel a valid hit.
  Keep inert surfaces inert. Share `Destination::admit`, the parsed browser opener and `Tunnels::open`. A Mac loopback
  of unknown locality cannot open until known. Linux opens locally without a locality lookup or tunnel hint. A failed
  lookup, untunnelable Cmd-click (including port zero or raw URL over 4096 bytes), cancelled consent or failed tunnel
  must never open locally. Allow a fresh deliberate local click when the existing rules allow it.

**2. Context menu.** Add link actions for the same labelled hits. Leave right-click elsewhere unchanged. Extend the
pointer-menu cases in the layers contract (R-MRDFC) and check `CONTRACT/keyboard-focus.md` for menu placement, focus and
dismissal. Use the shared menu and `Anchor::at_point` attached to the live transcript hit. Don't enable the text
editor's context menu. Preserve draft, focus return, selection, normal scrolling and existing table keys.

- Replace the passive hover with a menu containing the same full destination, warnings and applicable hint. Right-click
  works without a prior hover. The menu provides its own disclosure. Show **Copy link** and **Open in browser**
  (explicitly local on remote loopback). Offer **Tunnel and open** only in the Mac app for eligible remote loopback.
  Never offer an alternate route for a refused tunnel. Allow copy while locality is unknown, withholding navigation
  until known and shown. If disclosure cannot fit, allow only explicit copy with the destination accessible and a clear
  indication that it cannot be displayed in full. Never silently truncate a destination and enable opening.
- Put the escaped, isolated `DisclosureView` above the shared menu items. Don't use the shortened menu header as proof
  of visibility. Measure the entire panel including commands and help. Keep Copy first. When even the warning and Copy
  command can't fit, allow no action. If locality is pending, keep this menu copy-only and let the user reopen it after
  the check. No late change to what an arrow key selects.
- Keep early navigation and Enter in order. Bind Enter to the available choice in that menu and execute it once as soon
  as its first frame shows the required information. Never wait for another host response, activate a hidden command or
  replay a key into another menu or the editor. Escape, replacement or invalidation cancels pending activation. A
  pointer action needs a separate press on a visible command. Use shared highlight, Enter, Escape, outside-click
  consumption and focus restoration. No action from the release that opened it. Bind to the occurrence and session, keep
  placement fixed, dismiss on losing the anchor or hit validity, and revalidate on activation. A changed hint or route
  invalidates prior presentation. Reuse the same visibility and opening checks as above with an explicit route for menu
  actions. Don't synthesize a mouse event. Close the menu before raising the existing consent dialog. A stale action
  must neither write the clipboard nor contact the host.

### Spec compliance

Make these changes with the implementation. Reconcile summaries, details, enforcement and dated decision history.

- PR 1 replaces the confirmed line toggle in R-Z6HX9 only for eligible web labels. Record the single-address reveal, the
  mixed-line exception and inert clipped hits. In the GUI direct agent rules R-99F5K and R-NFHM0 distinguish printed
  addresses from labels requiring presentation on every platform, including the cancellation and hover rules above.
  Preserve source-based folds for everything else, including closing an open line from a clipped toggle label. File
  clicks remain independent. Keep R-47Y29's refusal with explanation when revealing a Mac loopback address.
- PR 2 adds the menu and explicit copy to those rules. Amend R-47Y29 in `CONTRACT/open-url-and-tunnels.md` to accept the
  same full Mac disclosure in the menu instead of prior hover, including ordered keyboard activation (R-G9FHQ). Keep
  known locality and unchanged disclosure for primary opening. In the layers contract add the link occurrence to R-MRDFC
  and opt into R-7W585. Use `Popover::menu`, `guards_auto_close` and `close_auto` on subject loss (R-REG31). Retain the
  anchor if it merely moves (R-2805S, R-SH3DN). Close normally on user dismissal or action. Take a fresh focus return
  mark before consent. Leave the Antigravity guide correction for docs refresh.
- Preserve the existing shared route and error handling (R-SZ05K, R-6D18Q, R-KJ5VF, R-0GZCQ). Treat text as untrusted in
  every presentation (R-BN9KY, R-07RYQ). Clear hover, menu and accessible data together on withdrawal. Preserve normal
  copy (R-NZ6AQ), clipboard ordering (R-KB6F9) and file checks (R-1JGRX). Use the shared warning quote limit (R-MFT3Y)
  without shortening the actual browser address. No new outbound access, host or wire changes, stored state, replay
  requirements, website requests or installer changes. Old and resumed replies use the same parser.

### Evidence for delivery

- Add grid-model tests comparing the same label and destination through both warning paths. Cover neutral text,
  misleading host and path, lookalikes, credentials, control escapes and long inputs. In `direct_agent/view.rs` test raw
  versus serialized URLs, query and fragment preservation, balanced punctuation, adjacent and mixed labels, code, equal
  text, invalid schemes, escaped targets, line limits and incomplete streamed syntax.
- Extend `direct_agent/tests.rs`. Keep the escaped-target reveal regression. Add the picker example from a synthetic
  assistant reply through real hit testing with the Mac platform seam and fake helm/browser. Assert no expansion, zero
  opens on hover, one tunnel request with exact original URL after consent and zero GUI browser opens for a tunnel.
  Verify the single rewritten open at the embedded helm's native opener. Exercise existing tunnel, refusal, stale and
  failed reads, local session, non-Mac, ordinary web, plain click, Shift, Cmd plus another modifier, double-click, drag
  and cancelled consent. No test should fetch a real picker.
- Test absent, covered, dismissed and oversized disclosures, duplicate labels and changed targets between hover, press
  and release. Exercise a wrapped label, scrolling away and back, reconnect and session switch. In `tests/tables.rs`
  include partial clipping, sticky heading occlusion, pan, resize, a reused row and regular selection versus Copy table.
  Assert the menu's exact actions, keyboard activation, focus restoration, one tracked write, no hidden URL in normal
  copy and no navigation from a stale menu.
- Force a paint and a locality result between press and release. Check only the clicked occurrence expands among
  identical labels, including on repeated lines. Try Cmd changes in both directions, Control-click, early Down and
  Enter, held Enter, Escape before paint and loss of the menu over a draft. Assert no submission. Test the warned copy
  with a long synthetic URL, superseding a pending file copy, and no write if the warning itself is covered.
- Run affected grid, direct-agent, table, layer and tunnel tests through the recorder plus GUI, spec and text checks.
  Compare a compact reply before and during hover and with the menu open at normal and narrow width. Demonstrate that a
  local browser and a tunnel cannot both open for one gesture.

## Choose Model, Effort and Permissions in the prompt strip

Use the [reviewed prompt strip](https://snippets.scode.org/s/farhelm-prompt-hovers/) at revision
`1c60f5e9c358f522b68b448c4b4d58df23c54899` as the visual and interaction acceptance reference for `prompt-setting-help`.
See also [Codex /permission](https://snippets.scode.org/s/farhelm-prompt-hovers/#permission),
[Antigravity /permission](https://snippets.scode.org/s/farhelm-prompt-hovers/#antigravity-permission) and
[Antigravity launched with YOLO](https://snippets.scode.org/s/farhelm-prompt-hovers/#antigravity-bypass). Require
side-by-side review and real interaction tests. A menu that merely offers the right actions is insufficient.

Use the running agent's model and effort offers. Keep the harness name inert. Hover shows the choices without taking
focus. Click and keyboard selection use the same settings as the slash commands. Show the scope and risk before a
permission change and apply it with one explicit selection. Keep names with spaces readable.

Guarded and YOLO simplify launch across agents. In a running session choose the actual native settings. Keep Farhelm's
conservative risk estimate separate from the agent's report and retain evidence of unrestricted access for the run. An
Antigravity startup bypass can coexist with Default. Preserve the draft during a switch. Codex accepts overrides with
the next turn and need not repeat them. Clear restores launch permissions. Keep existing model and effort persistence.

## Harness identity in the prompt strip

I want to see which agent will take my prompt even before it reports settings. The same model can run under different
harnesses. Use **B2 · Name first** in the [interactive comparison](https://snippets.scode.org/s/farhelm-harness-strip/)
as the visual target for the new segment and emphasis. The other variants are comparisons only. Keep the earlier prompt
mock for the rest of the layout and the Codex rules below for selection state. The replay illustrates the transition,
not the timing or copy of a real turn.

### What to draw

- Start the permanent ribbon with the short name in bold Farhelm green and the existing sidebar mark about 6 px to its
  right at about 15 px in its usual colors. Tint just that segment and its point dark green (mock `#20362F`). Align the
  first letter with the center of the green elbow's vertical stroke, about 5 px inside the ribbon. Keep the elbow
  anchored to the editor gutter even when a temporary pill precedes the name. Keep the same inset chevron and baseline
  as the adjoining segments. No “Harness” label, interface suffix, new line, click action or focus stop. Keep the green
  elbow and caret.
- Read left to right as **Codex** / Model `GPT-6.3-Astra` / Effort `medium` / Permissions `YOLO`, or **Antigravity** /
  Model `Gemini Neon` / Effort `High` / Permissions `Default`. All three values use the same normal weight and light
  terminal foreground. Keep the small muted labels. Preserve supplied spelling including `xhigh`. Never title-case
  effort or change the underlying choice ID.
- A picked slash command still gets its temporary leading pill when the menu is hidden. It says who owns that command.
  Keep the session identity immediately after it even for a Farhelm-owned command. With no settings, keep identity and
  the existing fallback hint when applicable. Omit missing fields and dangling dividers. Keep the queue count at the
  right. Draw the same strip once without the elbow wherever the editor is absent.

### One desktop change

1. Amend `CONTRACT/direct-agents.md` (R-QHC43) and the GUI's `direct_agent/CONTRACT.md` (R-F20D9) with the new order,
   color and fit rules in the implementation PR. The latter explicitly requires a green model today. Keep the
   picked-command contract and update the prompt strip module docs. No protocol, supervisor, persistence, launcher,
   terminal UI or mark asset changes.
2. Use the pane's session launch identity (the source of `self.agent` for slash commands). Get the short name from the
   exhaustive GUI harness mapping in `harness.rs`. Reuse the existing agent mark and ink path. Keep full launcher names
   elsewhere. Never parse a display suffix or infer the harness from settings, a picked command or a previous session.
   If identity is unavailable omit the segment, including its spacing. If only artwork is unavailable keep the name. A
   reconnect to the same session keeps its identity. Replace must take the new session's identity even if its settings
   haven't arrived.
3. In `direct_agent/view/prompt_strip.rs` pass identity separately from the settings through measurement, fit, ribbon
   painting and accessibility. Include it in any layout reuse key. Remove the model special case in `Setting::leads` and
   `weight` from both measurement and painting. Measure the bold name, mark, gap and joins exactly once at current zoom.
   Include the full name once in reading order and treat the mark as decorative. Leave host text escaping, selection
   precedence, qualifier placement, menu and confirmed descriptions alone.
4. Measure against pane width. Reserve the queued count first. Context still takes only spare room, losing the gauge and
   then the reading before it could force a stack. Use the existing single row (about 24 px), stacking labels above
   values (about 37 px) at 430 px or less or if the complete row won't fit. Keep the logo on the right while it fits.
   When tight, center the logo above the left-aligned name so the name stays nearest the elbow. Reclaim gaps and
   decoration, shrink the count and shorten the pill as today. Preserve whole labels and room for each value. Cut long
   values first and drop a crowded qualifier visually as today. If still short, drop the decorative logo before
   shortening the name. Ellipsize the name last and omit the visual segment if even a recognizable prefix won't fit.
   Retain the full accessible identity. Use the chosen strip height for editor and form budgets. No third row or
   horizontal scroll.

### Acceptance

Extend `direct_agent/tests/strip.rs` and the existing pane render tests. Check both harnesses with and without settings,
a missing effort, an unknown model, first attach, reconnect, session switch and Replace. Replay a Codex pick during work
through Next turn, Checking, confirmation and failed verification. Only the pair and qualifier change. Verify exact
case, normal model weight and color, stable harness, full accessible values and no new Tab stop.

Exercise a picked command, `16 queued`, context with and without the gauge, a long model and an open form, closed and
inert panes. Include combinations at 320 px and maximum zoom, 429/430/431 px and both sides of the measured fit
boundary. Check for clipping, overlap, duplicate marks for the same segment, stray separators, height oscillation and
lost draft or answer space. Compare wide and narrow captures for both appearances with B2 before accepting changed
goldens. Run focused strip and affected pane tests, GUI lints and spec checks.

## Codex model switches and startup notices

**2026-12-27.** Plan one stack in the next sitting. The original Codex implementation has landed. This supersedes the
separate “Next turn” line below and in the prompt design. Scope this to Codex (Farhelm). Leave terminal sessions, ACP,
launcher defaults and the separate removal of `· exp` alone. If both prompt changes are planned together, land the
suffix removal first to keep strip tests and screenshots in sync. Neither requires reopening the original plan.

### What went wrong

Two short prompts completed after two model picks. The strip kept the previous model on selection, then showed
`Unknown`. Each reply carried an amber warning. The supervisor had no saved override. Codex reported the second model
and Low effort on the stored conversation. That establishes the last configuration only. Neither the model serving each
reply nor the original gray startup event was retained in the history we could read.

I tested Codex 0.180.0 over stdio against a local simulated provider. Both changed models reached the provider. With
Farhelm's stable initialization neither switch produced `thread/settings/updated`. With experimental APIs on, both did.
On the stable API a metadata-only read returned each new pair both immediately after the start reply (before the
simulated provider finished) and after completion. Two separate ephemeral starts with the host configuration each
produced two root MCP `starting` events followed by two `ready` events. These were the only unhandled root updates
before input. They explain the gray notice in the reproduction. The separate configuration warning had no root ID.

Use the [app-server protocol](https://developers.openai.com/codex/app-server/) and the installed version's
`codex app-server generate-ts` (stable `Thread`, `ThreadReadParams`, `ThreadSettings`,
`McpServerStatusUpdatedNotification` and `WarningNotification`). Feature availability varies. Don't depend on a
generated notification type being emitted. No rollout files, private APIs, transcript inference, dummy prompts or
experimental opt-in.

### PR 1. Confirm the settings on the accepted start

In the supervisor's `direct_agent/codex/input.rs`, use the existing acceptance point for a local start (matching reply
or echo, once). In `settings.rs` keep unsent, sent, reported and saved choices distinct. If a validated root report
already settled the switch, do nothing. Otherwise, only for an accepted start carrying a switch, issue a `thread/read`
with that root's `threadId` and `includeTurns: false`. No polling, history load, resume or extra request on ordinary
prompts, steers, children or autonomous turns.

- Add a dedicated pending call in `codex.rs`. Correlate by numeric request ID, root and local start identity. Don't
  reuse the child or recovery handlers. Verify the returned thread ID, provider and root identity against the open
  conversation. Parse `result.thread.model` and `reasoningEffort` with the opening pair rules. A missing field differs
  from explicit null effort. Use the wire ID, never a display label. A thread setting describes the configured default.
  Keep `model/rerouted` as a separate turn-only override.
- Feed the complete pair through the existing comparison and persistence path. Require a match on every requested field.
  Save the whole reported pair with the confirming reply's output offset once. On a valid mismatch show what Codex
  reports, warn once and keep the last saved pair. A validated settings notification can win in either order with
  acceptance. Retire a redundant read and ignore its late reply. Always validate subsequent permission updates. A newer
  unsent pick survives settlement unless it now equals the reported pair.
- Capture the verified pre-switch pair. If a first read issued before completion disagrees with the request but exactly
  matches that old pair, it might be stale. Defer the mismatch and read once more at completion (immediately if already
  finished). Settle the second answer even if unchanged. A valid settings report cancels the retry. Two reads maximum,
  one outstanding. A first read issued after completion is already final. The retry guards against a possible delay
  across versions. I didn't observe one.
- Retire the turn, clock and reroute normally. Give each read the usual 60 s RPC deadline. Between a stale reply and
  completion require the original live turn and no outstanding read. Once the turn has ended and a local start is
  waiting, allow at most two more seconds. Arm this separate limit on either arrival order. Neither retraction nor retry
  extends it. Persist both absolute deadlines. Replay journaled replies before firing timers on adoption. A correlated
  answer processed before retirement wins. The first expiry retires the check as unverified.
- Gate only the idle branch of `can_send`, covering intake and dequeue. Keep the clear guard. Explicitly call `release`
  after settlement by reply, notification or expiry even on a silent stream. Respect other holds and recheck
  attachments. Process deferred Stop first. Reserve three pending slots against child lookups (read, prompt or steer,
  interrupt). Skip the check if it would use either of the last two. Budget the extra protocol write in `step_bound`,
  including an echo that also releases a steer and schedules a child lookup.
- A successor observed before settlement, including a goal continuation already known at acceptance, makes attribution
  unsafe. Settle unverified before handing over. Keep an already confirmed pair. Accept the occasional missed switch
  here to avoid saving the successor's settings for Restart. No read on its behalf.
- A rejected start gets no read. For unsupported reads, missing evidence, ordinary RPC errors, no spare request slot or
  timeout, retire the check, warn once and retain the last saved choice. Mark the whole pair unverified even for an
  effort-only change. Retain the attempt for display only. Never drop a retry as redundant, infer media support or
  silently carry stale effort into a new pick. For an effort-only retry on a previously known unchanged model, send that
  model explicitly with the requested effort. Otherwise require a model pick first. Clear uses the saved pair or omits
  overrides. Never resubmit a prompt. Ignore duplicate, stale and post-clear replies. Preserve protocol failure and
  lost-output handling for invalid envelopes or gaps.
- Cover the pending call in restore validation, reply dispatch, timeout, capacity reservations, failure cleanup and
  checkpoint-before-send. Keep old checkpoints readable. On adoption preserve the original deadline and correlation,
  never replay a start or issue a second check for one already in flight. Invalidate on a gap. Preserve the ordering of
  saved overrides across replay and plain Restart. Don't backfill older sessions from a stored thread read.

**Checkpoints (R-AE47K).** Allocate the next format (12 on this base) for the call, switch states, deadlines and
pre-switch evidence. Add real-host adoption goldens alongside the frozen ones. Reject new values under old headers. On
format 11 adoption an already accepted switch with no read settles unverified at the first admitted step after replay
unless a report settled it. Never hold the queue for a nonexistent RPC. An unaccepted start follows normal acceptance.
Require one matching pending ID per outstanding read or the live retry state above. Include PR 3's buffers in the new
format, advancing again with new goldens if the earlier format has shipped by then. The desktop wire version is
independent.

Reconcile R-A6JEC, R-H7VBZ, R-ACCKR, R-ZRWZT and the checkpoint rules in the same change. Keep R-072SE and R-3CZP5. The
stable read supplies **no proof of permissions**. Keep the opening checks, validation of every actual settings update,
unrestricted latch and interrupt path. Preserve R-2G0T3's requirement for fresh permission evidence after lost output,
including failure at its original deadline. Document that the stable connection cannot promise a notification for every
change. A gap can therefore still end a session on this version. No human review, new grant or change to Guarded.

### PR 2. Show the pick where the user made it

Change R-QHC43 in `CONTRACT/direct-agents.md`, the R-H7VBZ summary and GUI R-51AQN together. In the GUI's
`direct_agent/view.rs` and prompt strip, use the host-accepted selection as soon as the command succeeds. Never
optimistically persist a menu highlight. Resolve labels through the same choices as today. Use one row of settings with
the normal compact layout when narrow. Remove the duplicate white line and its height reservation.

| State                                          | Strip example                                                 |
| ---------------------------------------------- | ------------------------------------------------------------- |
| Idle after a pick                              | Model **B** · Effort High · Permissions Guarded               |
| A still running, B selected for the next start | Model **B** · Effort High · Next turn · Permissions Guarded   |
| B sent, confirmation outstanding               | Model **B** · Effort High · Checking · Permissions Guarded    |
| B confirmed                                    | Model **B** · Effort High · Permissions Guarded               |
| B refused, A still confirmed                   | Model **A** · Effort Low · Permissions Guarded                |
| Requested B, Codex reports C                   | Model **C** · Effort Low · Permissions Guarded                |
| B accepted, verification failed                | Model **B** · Effort High · Unconfirmed · Permissions Guarded |

Keep the harness green. Use a muted qualifier beside the pair, also for effort-only changes. During work make the
current reported pair available in the accessible description and menu. Mark the selection distinctly from the confirmed
current value. A steer still addresses the running turn. A newer pick C takes display priority over B's check, including
on B's refusal. Reverting an unsent choice, clear, rejection, mismatch and timeout redraw from the supervisor's state.
Don't invent effort when the provider selects the default. Explain in the menu and accessible description that an idle
pick applies to the next new turn and is discarded on Restart or successful clear. On verification failure say once that
it may have applied and choosing again retries it.

Today `ConfigOption.pending` merges an unsent pick and a sent switch. A busy flag can't distinguish them. Publish a
shared optional selection phase (next start or checking) alongside the existing values in session metadata, including
snapshots and live changes. Derive it from the same winning pair in `settings.rs`. Leave absent for other adapters. Use
an additive, display-only field on `SessionMeta`. With pending values but no phase, show the pick with a neutral
“Pending” qualifier. Old viewers can keep their old line. Test both directions and retained snapshots under R-GHG95 and
R-BHMV9. No version bump for that shape. Never base permission, dispatch, media eligibility or persistence on the
qualifier. Keep harness-specific decisions in the adapter. Preserve the existing fit priorities for queue count, context
meter and shortcuts. Test the editor at minimum width and maximum zoom.

Render a selection atomically. With a pending model but no pending effort omit the effort segment. Never borrow the
previous model's effort. For unverified results use a separate optional display pair of bounded IDs on `SessionMeta`.
Keep `current` unknown and `pending` empty unless there's a newer pick. Old viewers and reconnect acknowledgements
mustn't mistake the attempted pair for a pending or confirmed selection. Prefer newer picks, then the unverified pair,
then current. A fresh verified report clears the unverified display. If fitting sheds labels use the exact IDs. If it
drops a selection drop its qualifier too.

### PR 3. Handle startup notifications by meaning

Update R-GB1W8 and the Codex notification dispatch. After root filtering, consume `mcpServer/startupStatus/updated` for
`starting` and `ready` silently. Neither changes activity, consumes the unknown notice nor creates a work row. Ignore
cancellation on teardown. Surface unexpected cancellation or failure once per server and startup attempt. Key by root,
environment and server. Forget that key on `starting` or `ready`. Keep the last 64 failures, reset on a fresh
conversation and preserve deduplication on adoption. Never use a truncated label as the key. Use a bounded plain-text
server label and a safe reason. For `reauthenticationRequired` suggest signing in again. Otherwise suggest checking that
server's configuration. Never echo raw errors. A failed optional server doesn't fail a healthy conversation.

While awaiting start, resume or clear, buffer early failures by candidate thread using the same bounded keys and only
safe display fields. Handle the current root normally during clear. Apply retries and ready events to the buffer. After
committing the root and resetting deduplication publish only its remaining failures. Drop candidates on refusal.
Checkpoint both sets, cap each at 64 entries with ID and label bounds and evict oldest first. Expect cancellation only
during session shutdown, after protocol failure or for a retired root. Stopping one turn doesn't shut down a server.

Handle root `warning` separately with a bounded, safe notice. Use a fixed fallback for untrusted free text that can't be
safely presented. Keep unrelated, child and global notifications out of the root transcript. For genuinely unknown root
updates retain the one compatibility notice and log the method through supervisor tracing with bounded frequency. Accept
only short ASCII protocol identifiers for that field, substitute a fixed label otherwise. No parameters, messages,
settings, paths, tokens or raw JSON in logs. Unknown startup states take the unknown path. Keep request refusal,
malformed message handling and permission checks independent of notification suppression. Trace the first unknown method
at the existing once-per-run notice site. Replay may repeat the diagnostic. Never log raw warning text.

### Evidence to require before landing

Keep the real-binary timing check as an optional recipe for version changes. Use an isolated Codex home and local
simulated provider, delay the response until after the first metadata read and compare the provider request and the
reads at acceptance and completion for two switches. Run with stable capabilities. Don't use a live account for this.

- In the fake app-server suite reproduce two consecutive switches with no settings events. Assert the actual outbound
  overrides, one read each, matching strip state, no warnings and the second saved pair on Restart. Include effort only,
  null vs absent, mismatch, unsupported read, a newer pick, queued and retracted messages, echo before reply, finish
  before reply, same-pair cancellation, delayed stale reads, reroute and rejected start. Exercise both orders of
  notifications. Use a controlled clock for timeout and re-adopt on both sides of the confirming reply.
- Prove a model read cannot satisfy recovery or mask a permission change. Exercise queue release on every terminal check
  outcome, including read failure, and a waiting attachment whose eligibility changes. Test format 11 adoption with an
  accepted switch and queued input, stale then current and stale twice, a slow read during a long turn, a silent host
  after completion, a successor, and Low → High → failed verification → explicitly send Low again.
- Replace the GUI assertion expecting the extra line. Check idle, busy, checking, confirmed and refused states, keyboard
  and pointer picks, menu marks, accessibility, reconnect, narrow layout and no change in draft height. Compare light
  and dark references with no regression to Antigravity.
- Replay two interleaved MCP starts and two ready updates before the first prompt. Require zero notices, then one
  actionable failure despite duplicates, a fresh failure after retry, an independent root warning and one unknown
  notice. Include malformed and private strings, an unrelated thread and an unsupported request. Check logs too. Use
  failures before the opening reply on start, resume and clear, including a rejected candidate. Use deterministic
  fixtures. No paid turns needed.

## Remove the experimental mark from the prompt strip

**2026-12-27.** The maintainer chose to remove `· exp` from the editor edge. Beside `Context 13%` it reads like another
metric. This supersedes the trailing mark in earlier mockups. One independent GUI change covers Antigravity and Codex.
Keep the launcher warning, Agent tab chip, first transcript notice and experimental classification unchanged.

- Reconcile R-X7A0R and the prompt text sizing rule in `CONTRACT/direct-agents.md` with R-MVNCQ and R-F20D9 in the GUI
  contract. In `direct_agent/view/prompt_strip.rs`, remove the mark, its measurement, the gap between the two trailing
  labels and the stacking logic. Remove the strip's experimental flag and unused selectors. Keep the view's experimental
  lookup for the notice. No empty slot, separator or spoken suffix should remain.
- Reserve room for the queue count only when present. Fit the context meter in the remaining rule space, right-aligned
  at the edge or one cell before the count. Keep the existing order for dropping segments and then the reading. Preserve
  the command pill, settings, key hint and draft height rules. With nothing to show on the right, extend the rule.
- Update `tests/strip.rs` and the empty-draft test in `tests.rs`. Check both harnesses with and without context and with
  zero and 16 queued prompts. Compare ordinary and compact widths, including 320 px at maximum zoom. Check the form and
  closed views that reuse the strip. Verify the tab and first-line notice remain. Run the focused GUI tests, inspect
  light and dark screenshot changes and publish the updated references. Leave terminal sessions alone.

## Visual redesign before Codex

**Resumed 2026-12-21.** In real use, two short exchanges were dominated by turn labels, a protocol notice, the dictation
instructions and three copies of a long audio path. The transcript and timing plans delivered the interactions. Their
tests didn't establish whether the conversation looked like the proposal.

Plan all three pieces in one sitting. The layout establishes the visual target. The voice work needs information that
today's prompts don't retain, while reply formatting can proceed without it. Give each its own plan and make both
follow-ups depend on the layout with `(after …)`. Carry the visual target and comparison below into each goal. The
maintainer wants the whole phase to run without intermediate visual sign-off. Don't hold a plan for a layout review.
Have the reviewers compare the rendered result with the mock and correct discrepancies as the work lands.

### Bottom-aligned conversation and compact prompt

**Decision, 2026-12-24.** [Farhelm prompt](https://snippets.scode.org/s/farhelm-prompt/) is the single visual and motion
reference for planning, implementation and review of this change. Pin `scode/snippets` at
`0c6b02246c46fcc2d84399b575f65bc571be6c14`, `snippets/farhelm-prompt/{index.html,demo.js}`. Use the pane inside the
player. The earlier four-way comparison is retired. B won because the first answer, current work and draft stay together
even in a tall window, and incoming output never moves the insertion point down the screen. The tradeoff is that earlier
text moves up from the first wrap. The labels matter. “Default” on its own doesn't tell me which setting is at its
default.

This supersedes the earlier top alignment, plain editor rules, live `›` and separate settings footer, including older
examples below. Keep the existing sent-prompt mark. The player's clock jump, Enter to try a multiline draft, fake
workspace bar, sample strings, counts and abbreviated states are demo conveniences. Keep real keys, session chrome,
activity precedence, timers, question flow, work groups, notices and the counted new-lines pill. No layout switch, new
settings controls, extra inference, protocol or harness changes. This applies to every Farhelm interface. Leave terminal
sessions and shell tabs alone.

**One planning sitting, one plan.** The question dock and returned-prompt notes are already present on main. Use their
actual layout. No dependency on a new harness or another design pass. Start by checking the two geometry risks below in
the real GPUI test window. Then land two reviewable changes in order, each with its own specs and tests. The second
takes the first's viewport as given. Keep the TODO through the second. Recheck overlapping changes to
`crates/gui/farhelm-gui/src/direct_agent/view.rs` at scheduling and rebase. No intermediate visual sign-off.

#### 1. Put spare space above the conversation

- In `DirectAgentView::render`, keep the full-height tracked transcript scroller, focus stop and scrollbar. Lay out the
  experimental notice, connecting text, retained rows (including whole table elements) and local sending rows in their
  existing order as one column. Give it at least the usable viewport height with a single flexible leading gap and
  nonshrinking content. Check GPUI's min-height resolution in the actual parent. An equivalent full-height flex column
  with a zero-basis growing spacer and natural-height, nonshrinking children is fine. Never use end alignment that puts
  overflowing rows above scroll offset zero. Leave overlays, host frame, pinned controls and upload strip outside that
  column. A click in the gap selects no row.
- For viewport height V and natural content height H including ordinary padding, the extra gap is max(0, V − H). At
  equality it vanishes. Overflow must still scroll from the very first pixel to the last. No synthetic rows, reversed
  list, second vertical scroller, animation of the gap or one-frame jump on attach. Wrapped text, a fold, changed zoom,
  dock height or a new snapshot affect the same layout pass. A short closed transcript still ends above its status. An
  empty transcript consumes no invented rows.
- Measure the result through `RowPlaces::read` from the same viewport origin before the scroller prepaints. Include the
  gap exactly once in row positions. Keep the offset recorder after the clamp. Check row selection, drag, links, table
  hit tests and sticky headings against painted bounds. Invalidate stale link presses when geometry moves a target.
  Don't translate only the ink, rebuild transcript content on every tick or count the gap as output.
- Preserve `follow_tail` and R-Q76YA. Following tracks the bottom through wraps and the first overflow. A reader
  scrolled away keeps the surviving logical row at its inset where possible. Preserve existing clamp, trim and snapshot
  exceptions. In particular, opening a work group suspends following even if everything still fits. Keep bottom
  alignment while short, then hold the inspected header as close as scroll bounds permit through overflow. Never infer
  follow from zero range alone. End on the scroll stop, scrolling back down, the pill, send and `/clear` retain their
  existing meanings. Editor End and horizontal table pan do not resume following.

#### 2. Join the settings and draft

- Replace the old `status_line_element` placement after the editor and its bare top border with one strip directly
  attached to the input. Keep the real session bottom bar unchanged. Working and waits stay above the strip. Fold
  **only** ordinary idle Ready into the lit elbow and existing accessible Ready status, with no empty activity slot or
  duplicate visible Ready line. Preserve the visible Connecting, Starting, Sending, waiting, disconnected, failure and
  ended wording, reduced motion and current timing rules. Dim the elbow until ready. The caret means input focus,
  independently of whether the agent can take a prompt yet. Keep the text baseline fixed as activity appears or goes.
- In the normal stack keep transcript, in-flow upload strip, activity, voice, approval or question, warnings and clear
  notes in their current order. Put removable draft chips immediately above the strip, then the draft. Keep
  `slash::ANCHOR_ID` stable and the tracked anchor around the prompt area. Preserve menu room and the existing keys when
  the menu actually draws. A minimized question keeps the draft. An open form owns the editor's space, including when
  the editor is still focused at zero height. No stray elbow, cursor or send hint there. Keep the compact readout by
  itself in the existing status slot for a form or closed view, with the existing closed message and removable chips.
  Draw it once. Keep inert surfaces inert.
- Reuse `current_setting(Model)`, `current_setting(Effort)` and `current_mode()` with their existing name/ID fallbacks
  and ordering **Model** Gemini Neon / **Effort** High / **Permissions** Default. These are reported settings. Never
  substitute launch defaults, infer permissions from the shield or change the YOLO latch. Only use Permissions for a
  permission mode. A future harness with a different kind of mode must supply its meaning through its adapter. Omit
  missing pairs and their separators. Update on accepted changes and snapshots, including `/clear` and Restart. Keep
  each host value escaped and isolated in its own host-text element. Keep a stable accessible label and full value per
  pair. No clickable chips, new tab stops or icon-only labels.
- Keep the host queue count at the trailing edge when prompts are queued, including when no settings are known. Preserve
  the existing fallback key hint when neither settings nor count is present, including slash, waiting form and closed
  exceptions. If nothing applies, just extend the rule. Never add a second footer. Preserve the experimental notice,
  reconnect messages and returned-prompt counts.
- Match the dark segmented background, inset chevrons and fine rule extending from the last point to the right. Use
  small muted UI labels, terminal monospace values at secondary size, green harness name and light setting values. Use
  theme tokens on the terminal ground in both appearances. Match the rounded two-pixel elbow from the left underside to
  the first baseline, retaining the two-cell gutter and aligned continuation lines. The elbow stays put when the draft
  scrolls. Theme the accent from the dark wordmark's block (`#5CF08A`). Draw only the geometry.
- Size against the actual pane, using shaped escaped widths at current zoom. Reserve end markers first. Aim for the
  mock's 24 px single row at normal size. At 430 px or less, or if the measured pairs won't fit, put each label above
  its value in the same horizontal sequence (about 37 px total at normal size). Keep labels intact. Reclaim ornament and
  padding first, then ellipsize values within their own cells, longest first, keeping space for each. Retain full
  accessible values. At the 320 px floor with maximum zoom, keep labels at compact UI size, reserve the count and allow
  an individual value to reduce to an ellipsis. Test with `16 queued`. No overflow, third row or hover required to
  identify a field. Measure both sides of the breakpoint. Verify a real height saving against the old padded status plus
  borders at normal width.
- Share the strip's chosen height with `fit_composer` and the form budget. Revisit `TURN_PADDING`, `ASK_CONTROLS`,
  `STRIP_ROOM`, `use_padding` and `DOCK_SHARE` together. Budget from the pane less voice room, never from remaining
  transcript height. Avoid a width/scrollbar feedback loop. Lose decorative padding before sacrificing a draft line,
  warning, visible answer controls or their guard. Preserve the composer cap, slash refusal and presentation checks. A
  timer tick alone changes no geometry.

**Caret feasibility check within this plan.** The current `components/text_input.rs` path sets both text and caret color
through `TextInput::ink` and `ink_caret`. Pinned Kit 1.1.0 paints its own thin caret. Setting the color alone cannot
produce the approved block. Scope a presentation option to this composer, retaining its `TextInputState`, undo,
selection, IME and paste handlers. Keep the draft light and set caret ink separately. First test a clipped,
noninteractive paint pass after Kit using the textarea's public `range_to_bounds` at the empty UTF-8 selection. Kit
1.1.0 records its layout during prepaint. Put this pass after the input sibling, unlike the style setter which must
precede it. Keep the native green stroke at the same leading edge under the block so absent geometry still leaves an
insertion point. Check against actual glyph bounds with wide characters and combining marks. Confirm same-frame geometry
on first focus, empty text, newline, soft wrap, internal scroll and resize. Don't assume the last layout is current, add
the scroll twice, use hidden popup hooks, or estimate positions by counting bytes. Use the wordmark's 17.4 by 42.3
proportions (about 8 by 19.5 px on a 22 px line), scaled to the line, snapped and clipped to the input. Paint a solid
block at line end. Keep underlying glyphs legible mid-line. Preserve native editing feedback during composition,
selection and multiple carets. Never show two cursors, leave a block behind on blur or invent a blink timer. A steady
block is acceptable. If current-frame placement can't be established, report that specific gap before changing Kit,
forking the editor or accepting a thin caret as complete.

#### Contract changes and evidence

Reconcile `CONTRACT/direct-agents.md` R-P2FZ3, R-0STE1 and R-QHC43 explicitly. Today they keep the activity line between
turns, light a literal prompt mark and put settings **under** the editor. Update the corresponding summaries, details,
module R-F20D9, geometry in R-Q76YA and affected enforcement references alongside each change. Preserve R-X7A0R,
R-Q52B9, R-67S0N and the question, approval and keyboard contracts. Check component and theme owners if extending them.
Update older Ready examples and affected assertions when implementing. Never relax a safety guard to make a screenshot
match.

- Extend the real-text GPUI tests under `direct_agent/tests.rs` and `tests/{work,tables,pinned_time,questions}.rs`.
  Cover empty, one line short, exact fit, first overflow by wrapping, long to short after folding, resize in both
  directions, a cut snapshot, selection/copy, pinned table reflow and inspecting work through new output. Assert painted
  bounds, top reachability, scroll offset and unread counts. Check no change on repeated idle frames.
- Cover all subsets of advertised fields, blank names, long and escaped values, live changes, no settings with menu
  open, queued prompts, experimental on/off, ordinary idle before and after work, startup and loss. Exercise 320, 405,
  430, 431 and a wide pane, normal and maximum text size, shortest supported height, chips and voice, approval with long
  details, question auto-open then typing, minimize/restore, reconnect and closed chips. Verify single-line editor
  position, multiline growth upwards, caret clipping and absence on other inputs. Exercise actual Enter and Shift+Enter.
  Check screen-reader names and unchanged focus order.
- Extend `src/goldens/direct_agent.rs` with representative short idle, working with draft and narrow frames. Compare
  against Opening, Working, Typing, Multiline and Finished in the pinned snippet. Also drive Scrollback during streaming
  and return to latest. Record comparisons, dimensions, deviations and focused test results in the report. A still can't
  prove the draft stayed put. Use the existing fake agent and frame clock. No vendor turn or live install needed.
  Include the result in the prompt report.

### Conversation and activity

- Match the mock's terminal pane, excluding the replay controls. Give each prompt a subtle full-width tint, a strong
  leading mark and breathing room. Let the reply stand out. Separate exchanges more than adjacent lines within one. Keep
  the monospace grid. Make secondary text quieter through weight, size and spacing while keeping it legible.
- Pin the [current activity line](#pinned-turn-spinner) above the editor, with plan progress and elapsed time. Keep
  reply ages and durations visually aligned with what they measure. Put the duration on the work group when available.
  Drop redundant turn dividers and the repeated “turn N done” header. Keep cancellations, refusals, limits and recovery
  states unmistakable.
- A folded thought or tool gets one visual line even with a long title. Make disclosure obvious. Nest expanded output
  under the action with an indented rule. Use restrained color for changed lines and a clear failure marker. Follow the
  [command folding decision](#command-folding) below. Preserve access to the full retained details and scrollback.
- Retain the quiet experimental notice (R-X7A0R). Handle the documented session information update quietly at its source
  so new turns don't show `unhandled session_info_update`. Preserve notices for genuinely unknown updates (R-GB1W8),
  older history, actionable errors and lost-output warnings.
- Separate the composer and its hints from the conversation with thin rules. Check the transition from idle through
  listening and upload, including the meter, timer and input picker. Keep the exact approval and draft usable together.
  Preserve the existing approval safeguards and dictation send policy.

### Sent voice prompts

- Show a sent recording as one expandable prompt, e.g. `Voice prompt · voice-1.wav · 0:06` when duration is known. Put
  the generated instruction and full attachment path inside. Keep the user's own text visible. Fold only what Farhelm
  knows it generated. Never guess from a filename or matching prose. Leave the editable draft and the prompt sent to the
  harness intact.
- Plan for the origin of the generated instruction and the recording duration to survive queueing, retraction, recall,
  reattachment and supervisor restart. Today's prompt records contain only text and attachment paths. Check protocol and
  checkpoint compatibility. Show edited instructions and anything of uncertain origin in full, including older or
  replayed prompts without that information.

### Formatted replies and paths

- In the attachment row, tool title and reply, shorten long paths in the middle to keep the filename visible. Preserve
  the full text on expansion. Don't infer that a relative path and a file URI refer to the same file.
- Show Markdown quotes, emphasis, code and links readably, including the agent's quoted interpretation of a recording. A
  web label opens only after [destination disclosure](#open-a-web-link-from-its-label). Other compact labels still
  reveal their targets. Keep `file://` links inert. Preserve existing checks on fully displayed web addresses and file
  paths, escaping and copy of visible text (R-Z6HX9). Keep approval details exact throughout.

### Tables in replies

**2026-12-22.** Asked which plans landed in the last 24 hours, Antigravity sent a perfectly usable four-column Markdown
table. Farhelm styled the links and code but drew the pipes and separator as text. A long summary wrapped back under the
timestamp. I want to scan down the plan names and across to the corresponding PRs, even in a narrow pane. **Keep the
grid at every width.** Wrap within cells first. If readable columns no longer fit, scroll the table sideways, all
columns together. Never turn rows into vertical lists of fields.

Try the [animated table comparison](https://snippets.scode.org/s/reply-tables/). Toggle sticky headers partway through a
table, try the narrow pane and stream a reply. The browser mock uses illustrative data and preset column proportions.
Judge actual scrolling, wrapping and links in the desktop app.

Plan this as one follow-up after command folding and the spinner. Use the same assistant text for live Antigravity
replies, replay and later direct Codex sessions. Leave the agent instructions, tools, protocol, stored text and ordinary
PTY terminals alone.

#### Recognize the table

1. In the desktop direct agent transcript, recognize a block within a single reply before styling individual lines
   (`reply_into` in `transcript.rs`). Use the [GFM table syntax](https://github.github.com/gfm/#tables-extension) for
   the header, matching delimiter row, optional outer pipes, escaped pipes and column alignment. Respect quote
   boundaries and keep fenced code literal, including Markdown examples. Only assistant replies qualify. Leave prompts,
   thoughts, shell output and permission details alone.
2. Retain source ranges and one selectable logical row per header or body row. Share column geometry across those rows
   in `view.rs`. Reuse the existing inline styles, escaped host text and link handling per cell.
3. Require an unescaped table pipe on each body line (an outer pipe counts, even for one column). A completed pipe-free
   line ends the table even without a blank line. Pad missing trailing cells. Show an overfull line literally in place
   across the pane and continue with the same columns on the next valid row. These departures from GFM keep prose out of
   the table and surplus cells visible. An incomplete header or delimiter stays text. Don't join across a tool, a reply
   boundary or missing history. Never drop the tail of an interrupted answer.

#### Fit the table to the pane

Use the transcript font, a bold header, a quiet rule below it and subtle separation between logical rows. Keep the reply
mark and age in their usual places once per reply. No box around each cell. For example, a narrower rendering of two
rows from the reported case might look like this (illustrative widths).

```text
Landed (PST)  Plan                    PRs            Summary
──────────────────────────────────────────────────────────────────────────
12-21 23:46   direct-agent-           #5896, #5898   Draw links and quotes
              readable-replies                       in replies and shorten
                                                     long paths
12-21 19:52   direct-agent-turn-      #5887, #5888   Match the pane to the
              layout                  #5890, #5893   animated proposal
```

- Measure styled, escaped display text with the actual font and available width after gutters, gaps and timing. Start at
  natural widths. Protect short values such as dates and counts. Let lists wrap between PR numbers and long identifiers
  break at separators before squeezing prose. Wrap prose at words and split an unbroken token only at grapheme
  boundaries. A single long URL shouldn't dictate the width of every row.
- Give each column a minimum useful width. As a starting point try 12 monospace cells for long identifiers and 20 for
  prose, capped at natural width. Tune against the scenes below. When the minima don't fit, keep them and let the table
  overflow locally. Use the
  [Codex sizing approach](https://github.com/openai/codex/blob/rust-v0.179.0/codex-rs/tui/src/markdown_render.rs) as a
  reference. Its vertical fallback is expressly out of scope.
- Keep header and body on one horizontal offset per table. Support a trackpad, a draggable scrollbar and keyboard access
  on Mac and Linux. Show a directional cue on each side with more content, including midway down a tall table. Keep the
  cue clear of text. Keep the scrollbar reachable at the lower edge of the visible part of a tall table. Support
  Shift+wheel for a mouse. Leave frozen columns and a separate expanded view for later.

**One vertical scroll.** Add a sticky header row last, so it can be dropped independently. Once the header reaches the
top of the visible transcript, keep the column names there, aligned with their cells even while panning. The bottom of
the table pushes the header away with its last row. Skip sticking if the header would crowd out the body. Reserve no
extra space. Never pin the reply mark or age. Keep one logical header for selection, copy and accessibility. Don't let a
covered link respond through it.

The transcript owns vertical motion everywhere, including over the header, cells and scrollbar. No inner vertical
viewport, pause at table boundaries, scroll snapping or click to enter or leave. A predominantly vertical gesture with
slight sideways drift should coast straight through. Pan only on deliberate horizontal input. Never turn leftover
horizontal motion into vertical motion or let momentum move the next table.

#### Keep the reader's place

Show the header as soon as the delimiter line is complete. Show incoming cell text as it arrives. Size from the header
and first three complete valid rows initially. Follow [Adaptive table widths](#adaptive-table-widths) for later rows,
replacing the original freeze below. Bound measurements without cutting off displayed values. A sealed reply and the
same retained text on reattach must produce the same layout at the same width.

Keep following the bottom if already there. Otherwise hold the first visible logical row below any sticky header and its
position through reflow. Horizontal scrolling neither resumes following nor moves adjacent tables. Keep selection across
appends below it. Rewrapping and replacing delimiter syntax with a rule don't count as new output. Retire table state
when its reply goes away. Identical tables must scroll independently.

#### Adaptive table widths

**2026-12-24.** Plan one desktop change, independent of [redraw work](#redraw-cpu-on-long-conversations). The first
three Worker values took seven characters at most. Four later values each took 29. Farhelm broke each into five lines
while leaving room unused on the right. Keep the first sample's judgment about dates, lists, identifiers and prose. Let
later rows tell us when the sample was misleading.

**Reproduce first.** Use a four-column table in the real view. At a budget of 168 terminal cells including eight of
padding, arrange for the first three body rows to set natural content widths of 7, 21, 32 and 82. Use Worker, Plan, On
plan for and State, with a 21-cell plan identifier, a 32-cell age phrase and one 82-cell sentence that can wrap near its
end. Use short values elsewhere through row five. In rows six through nine give Worker a short name, a space and a
parenthesized hyphenated identifier totaling 29 cells, with short states. Use invented data. Verify these premises with
the bundled font. The Linux GUI experiment on b91e3dd7 gave the following results.

| Content widths | Lines saved from initial layout |
| -------------- | ------------------------------: |
| 7, 21, 32, 82  |                               0 |
| 25, 21, 32, 82 |                              12 |
| 28, 21, 32, 79 |                              11 |
| 29, 21, 32, 78 |                              15 |

The last cell of width matters. At 29 all four names fit. One State value wraps. Compare actual row bounds and the
position of following prose, including at one cell either side of a wrap boundary.

**Choose widths.** In `direct_agent/grid.rs` keep evidence in `Sizes` per table occurrence. In `columns.rs` keep the
allocator pure. Use the same styled, escaped, closed-label measurements, padding, minima, widest-glyph protection, list
allowance, 256-cell cap and fixed-order 2 to 1 prose weighting as today. Respect actual room after gutters, quotes and
timing. Keep the initial sample's minima and shares. A late long string alone must never create a new horizontal pan.
Honor a genuinely wider glyph even during a cooldown.

1. For each newly complete valid body row update the two largest observed natural widths per column. Count equal widths
   from separate rows twice. Ignore absent values and literal overfull lines. Start both maxima at the sample's natural
   width. Avoid measuring anything twice when the sample settles.
2. Compare three allocations in order. Start with today's fit. Next grow it toward the largest values using only
   leftover room. Finally fit from the same minima toward the second largest widths and spend any remainder toward the
   largest. This lets repeated values borrow space. Never exceed the budget unless the minima already do.
3. Deduplicate equal vectors. Estimate wrapped lines from cached glyph advances and legal break positions. Score a row
   by its tallest cell, a table by the sum including the header. Count rows whose height is independent of width
   equally. Pick the lowest total, breaking ties in the order above. Do not lay out three GUI trees. Check estimates
   against real wrapping, particularly separators, trailing blanks, combining marks and wide text. Keep today's fit when
   evidence is insufficient to justify taking space from another column.

**Apply sparingly.** Ingest every completed row in order. Never use a partial last line. After the initial sample,
compare to the currently displayed widths. Apply a different winner if it saves at least two lines and at least 10% of
current estimated height, or saves at least two on the newest row and at least one overall. After a move at body row N
wait until at least ceil(1.5 × N) complete valid rows before another live move. Coalesce a burst to one visible update.
In the example expect Worker to reach 25 at row six and 29 at row nine when delivered one row at a time. The thresholds
are tuning defaults.

- On table closure (`TableRows.complete`), always solve once from all retained evidence, ignoring the gate and previous
  winner. Include a sealed last row without a newline. Use the parser's boundary even if the turn continues. No forced
  motion if the winner is unchanged. Test cancellation, a gap and replay, including a truncated prefix. Never join
  across the gap or infer closure from a quiet interval.
- Hold automatic moves while selecting, pressing a link or dragging or panning the table, including momentum. Keep only
  the latest pending solve. Release on end, cancellation or focus loss, including closure mid-drag. Recheck identity and
  dimensions first. On explicit resize or font changes refit immediately and clamp pan. Keep the allocator monotone
  within each choice and check for winner flips on adjacent widths. If a drag oscillates, keep its allocation strategy
  through the drag and resolve at rest. Returning to the same settled width must restore the same final layout. Preserve
  the reader's anchor, follow mode and stationary-pointer protections above.
- Cache scores per distinct allocation. For stable candidates add only the new row's cost. Bound live rescoring when
  candidates keep changing. Start with a fixed budget of 128 rows and 64 KiB of measured text per reconsideration. When
  a full comparison won't fit, defer redistribution until closure. Still allow leftover-only growth on evidence of two
  lines saved on the new row if no displayed column shrinks. Avoid repeatedly scanning a prefix to discover the limit.
  Keep the 4,096-byte measurement limit per cell and sparse storage. Drop stale evidence on replacement, eviction or
  metric changes. No rescoring on a spinner tick. One full linear final comparison over bounded measurements is fine.
  Don't retain a shaped line per cell indefinitely.

**Acceptance.** Extend `the_first_rows_settle_the_columns` (R-PW8TS), replacing the unconditional late-row freeze
assertions while retaining partial-row coverage. Keep the approved first-sample and narrow-pan tests. Exercise byte,
row, burst and whole-reply delivery, two identical tables, same-length replacement, link disclosure, selection, sticky
headings and reattachment. Preserve R-Z6HX9 copy and all offscreen values for assistive technology. Update the owning
specs and test references with the behavior. No harness, parser syntax or wire changes.

Repeat the [seven width examples](https://snippets.scode.org/s/table-widths/) at 32 through 180 cells. A separate
approximate line counter found 245 shorter and 29 taller cases if every maximum could take space, 247 shorter using
spare space alone and 249 shorter with the three-way choice, none taller for the latter two (1,043 cases). This checks
the model, not a guarantee about actual fonts. At 92 cells try 40 short keys with 80-cell explanations followed by two
68-cell keys with short explanations. Unconditionally favoring repeated values added 22 lines in the model. Keep the
explanations readable. Alternate progressively longer values across three columns for 200 rows and check logarithmically
many visible moves (seven plus final in the prototype).

Record measurement counts, width changes, render passes and time separately on unchanged and changing layouts. Use the
long-conversation fixtures below, including sparse input. Bring back before and after frames at comparable sizes and a
streamed trace with the reader both following and scrolled up. Check the remaining desktop interactions under “Evidence
to bring back”. No timing thresholds in CI.

#### Input and copy

- Preserve the editor's Shift+Tab route to Transcript and Shift+PageUp/PageDown. Give a wide table an accessible name
  and keyboard access through the shared focus and scroll components. Left and Right pan only the focused table. Keep
  the editor's arrows for editing. Expose headers with cell values in reading order. While the table has focus, Up,
  Down, Page Up, Page Down, Space, Home and End still scroll the transcript. Specify this exception to the shared
  sideways stop in R-2ZY9Q and the transcript tab order in R-7Q1B1 with the change. Leave other stops alone. Keep
  Transcript nearest the editor among transcript stops. Return focus there if a focused table goes away. Never take
  focus on arrival. Keep the focused row clear of sticky content.
- Keep link checks and disclosure (R-Z6HX9) inside the cell. Never join targets across cells. A drag, a clipped target
  or content moving under a stationary pointer must never open a link. Test again after panning and after revealing a
  destination. Invalidate stale hit targets and hover checks on pan or reflow. Keep file URIs inert.
- Normal selection copies whole logical rows including offscreen cells. Separate displayed values with tabs and rows
  with newlines. Omit padding, rules and soft wraps. Preserve escaped text, visible labels and existing timing behavior.
  Offer a whole-table copy as tab-separated text once complete, accessible by keyboard as well as pointer. Include
  headers and all retained rows, omit reply metadata. Keep tabs and line breaks within a cell visibly escaped. Copy only
  displayed values, including the label of a closed link. Use the tracked clipboard path. Specify these distinctions in
  the copy rules (R-Z6HX9, R-NZ6AQ) as part of the work.

**Later improvement, outside the first table plan.** Offer a separate Copy Markdown action that explicitly includes link
destinations, even those behind closed labels. Preserve source syntax and escape unsafe characters visibly. Test with a
misleading label and an undisclosed destination. Keep ordinary copy unchanged.

#### What the prototypes settled

**2026-12-22.** These were isolated experiments with constructed inputs. They settle how to start. Desktop integration,
actual links, keyboard navigation, performance and physical trackpad momentum still need checking.

- **Keep rows in the transcript.** In a headless Linux GPUI 0.3.12 window, nesting horizontal overflow inside vertical
  overflow moved both offsets by 45 pixels on a vertical event and another 40 on a horizontal one. Restricting both axes
  still let two pixels of sideways drift through on a 60-pixel vertical scroll. With flat rows clipped and shifted by a
  shared X offset, all 18 synthetic vertical steps matched with sticking on and off, including reversal and push-off.
  Panning at the limits left Y alone. A simulated resize with explicit anchor correction kept the same row three pixels
  from the top. Use one clipped rectangle for sticky paint and hit testing. In the experiment an overlay at the viewport
  origin used unscrolled header and last-row bounds plus the transcript offset once. Clamp the top to the last row's
  bottom minus the header height as the table leaves.
- **Choose the axis per event.** Over overflow try `abs(dx) > 1.5 * abs(dy)` for intentional pans. Drop incidental Y on
  those events even at the ends. Otherwise route vertical motion normally and ignore drift. Convert Shift+wheel once,
  only if it hasn't already become X. Gesture phases aren't reliable across platforms. Remember only the X owner across
  a burst, never capture Y. Compare against ordinary transcript rows too.
- **Scan only the table syntax locally.** In 12 Rust examples, `pulldown-cmark` 0.13.6 with tables and offsets kept
  surplus text in the row range but omitted excess cell events and absorbed pipe-free prose. A 10,562-byte sparse input
  with 512 columns and 2,000 body rows produced 263,170 cell starts for 2,512 explicit cells. These are counts, not
  timings. Keep explicit ranges, split at pipes after an even backslash run, map decoded escapes back to source bytes
  and reprocess the terminating line. Omit implicit trailing cells from copy. Copy an overfull line as one escaped
  literal line.
- **Freeze the sample.** Try the [width and streaming study](https://snippets.scode.org/s/table-widths/). Across seven
  examples at every integer width from 32 to 145 the allocator respected its budget, never shrank a column as space grew
  and ignored late outliers. The plans example needed 57 cells minimum and 105 unwrapped. At 80 it gave the columns 11,
  19, 10 and 32 plus eight for spacing. Start with six cells per column, twelve without a nonempty sample. Keep a list
  item together. Cap natural widths at 256 cells. Distribute spare space in fixed order up to natural widths, two units
  for prose to one elsewhere per round. These are adjustable defaults. Use shaped text in the app.

#### Evidence to bring back

Recreate the 15-row reply with a simulated agent, introductory prose, four PR links in one cell, inline code, italic
review notes and a trailing paragraph. Compare before and after in the desktop renderer at normal width, at 720×560 with
the sidebar open and at larger terminal text sizes. Show natural fit, wrapped fit and overflow scrolled both ways. Check
row tracking, edge cues and the last column midway down the table. Record a continuous scroll down and back through two
tall tables with prose between. Compare sticking on and off, including a tall wrapped header. Keep it only if the
transcript follows the same motion throughout the gesture, including momentum, slight sideways drift and reversals, with
no jump, stall, duplicate heading or hidden content at either boundary. Test the vertical keys at both ends of
horizontal travel and resize until overflow disappears.

Split the stream inside the delimiter, an escaped pipe and a link. Append an unusually long final row while reading
above the bottom. Exercise cancellation, resize, two identical tables, replay and a history cut. Check actual clipboard
contents, keyboard reach, pointer hit testing and selection. Include wide characters, combining marks, misleading
controls, malformed rows, shell pipelines and fenced examples. Verify large and sparse replies stay responsive and all
retained values remain reachable. Record the comparisons and any deliberate differences in the report.

### Answer questions in the Farhelm interface

**Decision and authority, 2026-12-23.** Use
[Answering a question mid-turn](https://snippets.scode.org/s/farhelm-questions/) for planning, execution and review. Pin
`scode/snippets` at `45eab88350d1939a3827098eb32cd0930c849f14`, `snippets/farhelm-questions/{index.html,demo.js}`. Save
the source and reference frames in planning evidence. Recover that revision if the site changes. Use the dark pane and
“Reading the reference” with the three approved defaults **Open if idle**, **One at a time** and **Show the answers**.
No settings for the alternatives. Match placement, text hierarchy, density, transitions, keyboard and pointer behavior.
Exclude the player, scene controls, captions and scripted delays. Nobody gets an answer on a timer.

This governs questions. Keep [compact work groups](#compact-work-groups) and
[elapsed time](#elapsed-time-beside-the-spinner) for everything around them. The documented capabilities, safety rules
and differences below override simulated data and browser shortcuts. Carry the frozen reference, these differences and
the comparison tests into the executable goal and review instructions. No voice input, child history, new tool
injection, prompt instructions, model summarization, terminal interface changes or new harness implementation.

#### What Antigravity actually sends

[Google](https://antigravity.google/docs/ide/extensions/acp/) documents form elicitation and chat fallback.
[ACP v1](https://agentclientprotocol.com/protocol/v1/elicitation) defines the capability, schema, request and reply. Use
those contracts under R-K9N6P. The following are fixture examples from fresh `agy acp --stdio` 1.6.3 sessions (protocol
1, default mode, empty temporary workspace, no client filesystem or terminal). Repeat with the same synthetic choices
only with opt-in. Keep raw sessions out of the repository.

- Ask once for Coffee, Tea or Water, with a recommendation, short descriptions and custom input. Without elicitation the
  tool showed pending, the agent printed numbered chat and returned `end_turn`. With
  `clientCapabilities.elicitation.form: {}` it sent `elicitation/create`, mode `form`, the current session ID and a tool
  call ID matching the pending call. Replying `{"action":"accept","content":{"q1":"2"}}` selected Tea. The call
  completed and the original prompt finished with the answer. No second prompt.
- The field was a string with `oneOf` entries like `{"const":"2","title":"Tea — Light, aromatic infusion"}`. The
  recommendation and explanation were part of the title. Show the entire title verbatim with normal escaping. No
  splitting, inferring a badge, preselection or guessing that option one is recommended. Only draw separate metadata
  when documented as such. Keep labels separate from the exact values to send.
- A second optional string field had title “Other” and a description identifying the question. Sending only
  `{"q1_other":"Cocoa"}` worked. After a 12-second wait, sending both `{"q1":"2","q1_other":"Cocoa"}` returned both Tea
  and Cocoa. This establishes neither an expiry time nor an override, note or pairing convention.
- Asking together for a format, several colors and a report title yielded **one request with six properties**, no
  `required` list, including three optional text fields. Even the title got choices. The color field was an array with
  `items.anyOf` titled string constants. Returning `{"q1":"2","q2":["1","2"],"q3":"2"}` gave CSV, red and green and the
  second title in the same turn. Preserve string values and arrays, including numeric-looking strings.
- Both decline and cancel completed the tool and the agent reported a skip. One run was interrupted after tool
  completion and the isolated cancel repeat finished normally. A separate `session/cancel` while withholding the answer
  produced a failed tool update and a cancelled prompt. No separate withdrawal was necessary. Changing the advertised
  `mode` to `plan` also produced a working form. No broader mode guarantee follows.
- One native delegation produced no form. The parent reported that the child couldn't ask. Don't infer a general
  limitation or invent child attribution. Route only by documented identity.

#### Represent the form without reverse engineering it

- Offer form mode only, on a newly initialized ACP connection once the entire path works. Leave existing connections on
  their negotiated capabilities. The [plain chat](https://snippets.scode.org/s/farhelm-questions/#plain) scene stays
  ordinary chat, even if a pending tool or a numbered list looks familiar. No Waiting, buttons or synthetic answer from
  titles, output, thought, raw inputs or transcripts.
- Parse the restricted ACP schema at the adapter. Carry ordered fields with stable opaque handles, titles, descriptions,
  requiredness, constraints, choices and declared defaults. Show the requester and message. Support plain strings,
  booleans, integer and number fields, single and multiple enums including named and untitled variants. Preserve native
  types and exact keys. Validate locally and again against the original request at the supervisor, including required
  fields, lengths, ranges, formats, cardinality and membership. Distinguish omitted, empty, false and zero. Reject
  duplicate keys before lossy map decoding, ambiguous values and unsupported constraints. Keep defaults visible and
  editable. Never auto-submit.
- **Important difference from the mock.** ACP doesn't document a relationship between fields. Don't match `q1_other` by
  suffix, order, label or prose. Render fields in received order, with full titles and descriptions.
  - **Two-field coffee frame.** One choice field plus one optional plain text field fits on the
    [single screen](https://snippets.scode.org/s/farhelm-questions/#single). Show the separate labeled input in place of
    the synthetic replacement row. One Submit. Allow choice alone, text alone when the choice is optional, or both. Keep
    both visible, editable and individually clearable. If both have values, explicitly show “Both answers will be sent”
    before submission. No hidden pairing or automatic clearing. A single field also goes straight to Submit.
  - **Six-field frame.** For larger forms and other batches, one property per step with stable numbers (e.g. “Other · 2
    of 6”). Offer Skip on optional fields and Review now once all required fields are valid. Review shows skipped fields
    and exactly what will be sent. Let the user clear a prior value and return to review. Never send an empty form by
    accident. With nothing entered, offer Decline and Cancel question.
  - Support a custom replacement row or attached note only where documented. Both frames must work with arbitrary
    renamed keys and reordered fields.
- No URL capability, credentials, secret entry, HTML, clickable form links, automatic fetches, command grants or generic
  Allow button. Treat form contents as untrusted plain text (R-TVR0D), separate agent text from Farhelm controls, and
  warn users against entering secrets. Reject recognized sensitive requests. Don't promise to recognize every secret
  from prose. Return invalid params for unadvertised modes or malformed parameters, decline unsupported valid requests
  in full with a local explanation. Never truncate a form into a different question or invent a fallback prompt.

#### Interaction and acceptance frames

1. [Single question](https://snippets.scode.org/s/farhelm-questions/#single). Pin the request in the editor area, never
   a window modal. Replace Working with the steady question header and known total turn time beside it, including the
   wait. Preserve plan progress. No duplicate status line or countdown. Keep the transcript independently usable,
   anchoring the reader when the dock changes height. Only the field body scrolls when necessary. Keep requester,
   navigation and actions reachable at 720×560 and maximum text size. Wrap labels and descriptions. Never steal focus
   from another session, shell, selection, dialog or menu.
2. [Mid-draft](https://snippets.scode.org/s/farhelm-questions/#draft). Open automatically only in the active, visible,
   uncovered pane with an idle, empty editor. Treat attachments, composition, paste, an active key sequence and other
   prompt interactions as busy. Otherwise show the pinned strip and a keyboard-reachable Answer action. Keep typing in
   the original editor. Don't auto-open later when the draft empties. Save text, cursor, selection, attachments and
   history position across the swap. For a pending blocking form (including when minimized), the maintainer chose an
   explicit exception to R-ATSYP. Keep ordinary draft Enter local with an explanation. Permission-only waits keep
   today's queue behavior. A race already accepted by the host follows the prompt queue. A form answer never enters
   prompt history or consumes a held prompt. Protect existing prompt capture, transfer and pending auto-send as busy.
   Even a minimized form keeps a finishing upload as a draft (extend R-27FD6). A consumed key stays consumed (R-6VHWT).
   No new recording UI. Evaluate idle on first visible presentation, including switching to a previously hidden session.
   Require 400 ms without editor activity before automatic opening. If typing races that opening, preserve it. Before
   deliberate interaction with the form, route unbound printable text, paste or composition back to the draft, minimize
   and keep subsequent keys there. During the guard, even digits belong to the draft. Never drop a prefix and treat the
   remainder as shortcuts. After explicit focus in the form, keep typing there. Restore the saved editor on exit.
3. [Batch](https://snippets.scode.org/s/farhelm-questions/#batch),
   [multiple selection](https://snippets.scode.org/s/farhelm-questions/#multi),
   [note](https://snippets.scode.org/s/farhelm-questions/#note) and
   [review](https://snippets.scode.org/s/farhelm-questions/#review). One step at a time with progress, named tabs, Back
   and Next. Keep all steps reachable with many or repeated titles. Arrows move, Space toggles, visible numbers and
   clicks select without sending. Type in a supported text field, leaving digits as text there. Enter advances a valid
   step or submits a single screen. Review the whole batch, Edit any field and return to review. Only explicit Submit
   answers sends the batch. Show validation errors in place.
4. [Minimized](https://snippets.scode.org/s/farhelm-questions/#mini). Escape leaves text editing, then minimizes.
   Preserve form state including review, scroll and highlight. While minimized, Escape must not accidentally cancel the
   turn. Keep an explicit stop action. Separate Decline, Cancel question and Stop turn. Only the first two send the
   corresponding form response without stopping. Guard irreversible actions like approvals (R-N40W8, R-K1HWE): fresh key
   or click against the same shown content after 400 ms uncovered and active, including after reconnect, review
   transition, a covering approval card or changed request. No repeat, click-through, IME commit or stale press can
   submit. Don't reset on ticks. Don't let question shortcuts act on permissions or vice versa.
5. [Answered](https://snippets.scode.org/s/farhelm-questions/#done). Show the question and answer or compact batch
   answers in one expandable row with age. Ellipsize the summary only. Expand to all original fields, options, skips and
   submitted values. While sending, lock the controls. Show failure or uncertainty honestly, never claim the agent
   accepted or acted on a local choice. Resume Working on the same open turn once no blocker remains. Keep the decision
   outside routine work groups. Suppress a redundant empty tool row only with an unambiguous documented association.
   Retain actual errors, output and later replies. Never suppress chat by matching text.
6. [Withdrawn](https://snippets.scode.org/s/farhelm-questions/#lost). Remove controls and explain the outcome. A
   declined, cancelled, lost or withdrawn question leaves a compact outcome without unsent values. Reopening old
   transcript details never restores actions. [Optional](https://snippets.scode.org/s/farhelm-questions/#optional) is
   for future nonblocking requests. Keep Working and the normal editor usable until explicitly opened.

#### One implementation plan with ordered PRs

Plan this Immediate item in one sitting. Order after compact work groups and the elapsed-time item if both are queued.
Recheck overlapping prompt-ID, ask-bar guard, queue, clear, checkpoint and tool-loss changes on current main. Reuse
landed behavior, coordinate overlapping writers and never depend on a nonexistent queue entry. Keep this feature
unadvertised until the last PR. No research-only prerequisite.

1. **Protocol and persistence.** Give `farhelm-proto`'s direct-agent stream a bounded pending-question snapshot, request
   and resolution events, submitted decision history and a typed response command with a receipt. Carry them through
   helm, supervisor and desktop. Keep the original schema and RPC IDs host-side. Bind an opaque local request identity
   to run, live agent connection, session, conversation generation, turn, request ID and immutable content. Preserve the
   JSON-RPC ID type. Use unique field and option handles within that identity. Optional `toolCallId` is correlation
   only. Never identify by label, order, RPC ID alone or selected session. Bump the helm–supervisor protocol together
   and update every sender, consumer and compatibility test. Leave the long-lived agent-host byte transport alone. Add a
   new frozen checkpoint version with goldens. Read all predecessors as having no negotiated form support or pending
   questions. Persist negotiation, local identity allocation, exact pending state and pending writes. Checkpoint before
   writing and replay only bytes the host hasn't accepted (R-650Q4). Never retry an answer as a new request. No
   automatic resend from the desktop.
2. **Supervisor and ACP.** Handle `elicitation/create` separately from `session/request_permission`. Accept only live
   negotiated forms in the current session on a known open turn. Reject setup, historical load, wrong-session,
   request-scoped and ambiguous traffic without opening controls. For valid unsupported requests send decline. On submit
   send one result on the originating request with `action: accept` and typed `content`. Send `decline` or `cancel`
   without content for explicit refusal or dismissal. Keep approval options, Guarded and YOLO independent. Never infer
   that a completed tool means a positive answer. Reject stale or competing commands atomically before any write. Fail
   the protocol safely on unresolved duplicate RPC IDs rather than answering the wrong caller.
   - Keep pending forms independent of history trimming. Budget at most eight forms, 32 fields per form, 64 choices per
     field and 64 KiB total encoded pending forms as initial ceilings. Bound answers and the full expanded history event
     together to fit a single retained event. Check escaped wire sizes (64 KiB input and 1 MiB output including
     envelopes, R-7KWMV), field and ID limits, combined snapshot with maximal permissions and prompts, 16 MiB
     checkpoint, worst single-step cancellation fan-out and reserved outbound space (R-PS4ZX). Tighten limits to the
     proved fit. Refuse before presenting anything that can't fit. Enforce text capacity as the user edits. Keep values
     and raw requests out of logs and diagnostic summaries.
   - Restore pending requests on exact replay of the same living host, including viewer detach and supervisor adoption.
     Freeze inputs and clocks on disconnect, reconcile against a fresh snapshot and rearm the visibility guard. Keep
     unsent edits locally only for an unchanged live identity. No durable draft requirement across app exit. If no
     longer pending, reconcile sent, uncertain or withdrawn from authoritative state. Never show an action based on
     retained history. On output loss retire suspect forms with a warning, follow the existing gap guard for new
     requests and don't transfer an answer across the gap. Resolve still-live requests safely or fail the session
     visibly if ownership is uncertain. Honour protocol cancellation, turn end, stop, supersession, clear, exit and
     replacement. Stop must reach the agent even with the form unanswered. Never wait for a separate form withdrawal
     before retiring a finished turn.
3. **Status and input routing.** Reconcile the permission-only Waiting rules (R-CGZ9J, R-E7RV8), R-7SXR6, R-ATSYP,
   status and prompt dispatch in the same behavior change. Treat a live ACP form as blocking by Farhelm policy. While
   any blocker remains show Waiting with the existing sound preference and transition deduplication. No alert replay on
   minimize or redraw. Preserve error, disconnected and exit precedence. Keep confirmed concurrent work protected from
   automatic suspension and unconfirmed Restart as in the Codex design. Don't infer background activity from the waiting
   tool itself. Preserve normal Waiting policy absent evidence of concurrent work (R-AM9XZ, R-4ANQM). Keep held prompts
   retractable, preserve refusal of agent delivery (R-6Z7RJ) and re-evaluate dispatch after the last blocker under
   R-S4ME6. Append any released prompt behind the answer. Keep the cancel gate until turn end. A deliberate `/clear` on
   a ready agent still discards held prompts and reports counts, leaves the form alone and refuses only the conversation
   switch (R-QHC43, R-BWGME). Refuse settings changes that would strand a question. Show outstanding count. Give
   permissions priority, then forms in arrival order. Preserve displaced drafts, protect against stale keys on every
   switch and never let a minimized form hide a pending permission.
4. **Desktop and activation.** Implement the frames above with real fixture traffic. Reconcile direct-agent, keyboard,
   notification and module contracts, changelog and tests as each behavior lands. Enable negotiation for fresh launches
   only once all layers can answer. No automatic restart or silent change to a running connection. Leave Codex and
   Claude implementation to their own plans. Codex maps by question ID, respects `isBlocking` and `isOther` and has no
   generic decline response. Keep connector consent separate. Claude maps by original question text with the original
   input. Expose only controls each provider supports. Keep all ACP details out of shared UI.

#### Which request gets a reply

Apply these once per live RPC ID, in the supervisor's input order. Check attachment ownership through delivery
(R-HCKBW). Scope local answer commands to the current attachment as well as the immutable request. A refusal must
identify the attempted submission so the editor can unlock its own unchanged form, independent of warning order.

| Event                                                                                                          | Result on the originating ACP connection                                                                                                                                                                                                                                |
| -------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Submit, Decline, Cancel question                                                                               | Send the selected response above exactly once. Minimize and viewer disconnect send nothing.                                                                                                                                                                             |
| Stop turn                                                                                                      | Checkpoint one `session/cancel` followed by `cancel` for each outstanding form alongside permission cancellations. Cancel later arrivals on the stopping turn immediately. Don't reverse an already committed answer.                                                   |
| Setup, replayed conversation load, clear in progress, wrong session, no open turn or unsupported request scope | Reply `cancel` to an otherwise valid form. No controls. Journal recovery of the same live connection is distinct from historical conversation load.                                                                                                                     |
| Unsupported or over budget but identifiable valid form                                                         | Send `decline` with a local notice. Malformed params or unadvertised mode get `-32602`.                                                                                                                                                                                 |
| Agent [cancels a request](https://agentclientprotocol.com/protocol/v1/cancellation)                            | Match `$/cancel_request` only to an outstanding incoming form on the same connection. Withdraw controls, checkpoint and reply `action: cancel` to the original request. Never answer the notification. Ignore unknown or already resolved IDs. A committed answer wins. |
| Turn ends with outstanding requests                                                                            | Cancel still-open requests on a usable connection. Never answer an already settled request twice. Ignore late clicks.                                                                                                                                                   |
| Gap, broken connection or failed run                                                                           | Invalidate actions immediately. Cancel only on an intact connection with unambiguous outstanding IDs. If loss prevents that guarantee, fail the affected run visibly. Never send on a replacement connection.                                                           |

#### Evidence before delivery

- Use a scripted ACP peer in normal tests. Replay the positive and negative cases above, reordered labels and
  properties, omitted tool ID, unknown optional metadata, unsupported schema, oversized values, Unicode, control
  characters, wrong scopes, changed or duplicate IDs, concurrent forms and permission waits. Assert exact outbound JSON
  types, one answer, no extra prompt, no automatic default, correct turn and queue release. Exercise the old
  capability-off path and unsupported URL mode. No vendor calls in CI.
- Inject disconnection before submission, after checkpoint and after host acceptance. Race two answers, cancellation, a
  queued prompt, a gap and Restart. Prove re-adoption with history trimmed, checkpoint upgrade, frame limits, no
  duplicate delivery, no resurrected controls, correct notifications and no regression to approvals or suspension. Cover
  a late form after Stop, busy `/clear` with held prompts, transfer finishing under the strip, and answer refusal. Race
  Submit and agent withdrawal in both orders. Type `use 2` then Enter across automatic opening and past the guard.
  Expect the intact local draft and no outbound answer or prompt. Check a hidden tab on first activation.
- Drive real desktop input with fixtures for every applicable scene and both widths used for work groups. Compare the
  actual pane side by side with the frozen reference, including maximum zoom, reduced motion, key repeat, text
  composition, active draft and attachment, covered controls, reattachment and long forms. Include the six-property and
  two-field examples separately. Record differences and correct them before delivery. The synthetic optional scene is a
  later Codex check. Real harness repeats remain opt-in.

### Compact work groups

**Decision and authority.** Use [One line for the work](https://snippets.scode.org/s/farhelm-work-groups/), its dark
pane, transitions and “What to match” as the acceptance standard for this change. This supersedes the older animated
turn, spinner example and earlier default layout decisions wherever they show intermediate work or a completion footer.
Carry that URL, these exceptions and the comparison requirement into the executable goal and review instructions. The
approved source is `scode/snippets` revision `f1581a8a9e1604971c8f2ff1a905528e97db8f19`, directory
`snippets/farhelm-work-groups/` (`index.html` and `demo.js`). Use that revision if the live page changes. At planning
save the reference frames and source in the plan's evidence space. If unavailable, recover the approved version before
visual sign-off. Don't redraw the target to fit the implementation.

Match hierarchy, density, placement, transitions and interaction. The player, speed, captions, fixture prose, sample
clock values and browser mechanics are illustrative. Keep native text metrics, colors, the existing pinned spinner, age
and accessibility rules (including no age on streaming text), input and safety behavior. The page sets the target for
the implementation, it doesn't change today's spec by itself. Reconcile the contracts below in the behavior PR. Report
any further conflict instead of silently choosing the older mock or hiding information.

#### Scope and order

Plan this alongside [pinned timing](#elapsed-time-beside-the-spinner) as two separate plans, work groups first. Use one
executable plan with a short ordered PR stack for grouping. This is a desktop projection of the existing stream for
Antigravity in the Farhelm interface. The shared view should work for future harnesses. No adapter, protocol, durable
history, prompt, model instruction, terminal interface, global verbosity toggle, child integration or redraw
architecture change. No dependency on the rename or the Mac walkthrough. Before claiming files check intervening prompt,
table, recovery and transcript changes. Order overlapping row or fold work rather than developing two replacements for
the same layout. In particular, if `direct-agent-prompt-ids` is still pending, put this plan after it. Preserve its
prompt identity, queue and reconnect handling. Check the landed gap guard and lone-CR handling when refreshing the
fixtures. Don't make the feature depend on unrelated slash menu work.

1. **Characterize the stream and capture the baseline.** Extend the fake session and real renderer scenes in
   `crates/gui/farhelm-gui/src/goldens/direct_agent.rs`. Use the same deterministic input for the before and after
   frames below. Preserve the existing command, approval, voice and table scenes. Pin the retained events, command
   outcomes, current fold choices and replay equivalence independent of row presentation. No release behavior change.
   Record which fields survive live trim versus snapshot truncation. Use only retained evidence in the expected rows.
2. **Isolate the projection.** In `crates/gui/farhelm-gui/src/direct_agent/transcript.rs` build a pure projection from
   retained items to ranges, contributions, heading values and surviving choices. Test it before turning it on. Keep
   unwired code test-only in this PR. Use table-driven traces and a bounded deterministic sequence generator. Compare
   the incremental result after each event against a fresh derivation from equivalent evidence and choices.
3. **Prepare the row machinery.** Generalize heading positions, length accounting, fold dispatch and anchor mapping to
   two levels. Exercise nested ranges in tests. Keep production on the old layout and require unchanged goldens, copy,
   scrolling, focus and unread counts. Update the internal descriptions with the refactor.
4. **Ship grouping and inspection together.** Connect the projection, both layouts, controls, view and grid, cache,
   inspection behavior, copy, accessibility and tests. Update specs, affected goldens and changelog with the switch.
   Never land collapsed output without a working way back into it.
5. **Verify and correct before delivery.** Run the walkthrough and comparisons below on the combined change. Fix
   discrepancies within the stack, record evidence and remove the TODO in the PR that delivers the behavior. No
   intermediate maintainer sign-off. Keep the separate CPU work in this effort.

#### Storyboard and supported signals

- [Submit](https://snippets.scode.org/s/farhelm-work-groups/#send). The prompt joins the conversation. Keep Sending,
  then the running clock above the editor. No empty group for a submission or a turn start. Preserve existing prompt
  echo, queue, recording, approval, connection and draft behavior.
- [Working](https://snippets.scode.org/s/farhelm-work-groups/#live). The first thought or tool gets one quiet, initially
  closed disclosure. Update the same row through mixed kinds, parallel calls, quiet stretches and failures. A thought
  alone reads `Thinking` while current. With calls, show counts in a fixed order, e.g.
  `13 reads · 2 commands · 1 failed`. Keep raw thinking previews, paths, output, command metadata and empty tools behind
  the disclosure. Never duplicate a live command in a second transcript row.
- [Retry](https://snippets.scode.org/s/farhelm-work-groups/#retry). Append a small amber failure count. Don't turn the
  outer row red or force it open. Retry is a new call. A later successful call doesn't erase the earlier failure.
  Inside, show the original failed command in its existing error treatment, open by default. Keep unknown exits neutral.
  Never infer resolution, task success or process status from a reply, title, output or tool completion.
- [Subagents](https://snippets.scode.org/s/farhelm-work-groups/#team) and
  [Thinking](https://snippets.scode.org/s/farhelm-work-groups/#thinking). Keep the existing activity line independent of
  folds and counts. Follow the [spinner rules](#pinned-turn-spinner) including approvals above other activity and no
  stale action across uncertainty. Keep supplied plan progress visible. Don't introduce a transcript row per tick. A
  supported roster stays pinned and separate, even if the parent finishes. **Antigravity today has no such roster or
  reliable delegation kind.** Its two generic invocations add `2 tool calls`, even when separated by thoughts. No title
  matching, synthetic children, transcript polling or child history. See
  [event findings](#subagent-event-contract-findings).
- [Answer](https://snippets.scode.org/s/farhelm-work-groups/#done). Stream the answer outside the group. Settle on the
  matching normal turn end, never on first text or silence. Change the same header to
  `Worked for 48s · 1 failed command`. Keep the disclosure and its state. Use total elapsed turn time once, including
  approvals, never summed tool time. Keep native span precision and use a compact value (e.g. `1m 03s`). No second
  completion row. [Clean](https://snippets.scode.org/s/farhelm-work-groups/#clean) omits the suffix.
  [Plain reply](https://snippets.scode.org/s/farhelm-work-groups/#chat) has neither a work row nor a normal footer. A
  retained thought is inspectable work even without tools. Use `Thinking details` when no longer current and the usual
  work duration on settlement if known. Never label turn time as reasoning time. For a normal stop with neither work nor
  reply keep an explicit quiet completion indication.
- [Turn failed](https://snippets.scode.org/s/farhelm-work-groups/#failure). Keep counts. Preserve the actual explicit
  stop row and any known duration for errors, refusals, limits and cancellation. Preserve the agent's real phase, exit,
  loss notices and recovery actions. Don't manufacture an exit or recommend Restart on every error.
- [Expanded](https://snippets.scode.org/s/farhelm-work-groups/#open). Reveal the retained detail inline at the group, in
  order, with one transcript scrollbar. Reuse existing thought previews, read/search groups, individual drawers, links,
  diffs, durations, line counts, output preview and full-body controls. Follow the mock's inner defaults too. Start
  running and completed drawers closed, including generic tools and edits. Open confirmed failures, rejected commands
  and cancelled commands by default for inspection. Leave other cancellations closed. Don't automatically close manually
  opened output. No extra grouping of repeated empty calls inside this version. Closing and reopening the outer row
  changes none of the inner choices.

#### What belongs together

Project the flat retained items. Never rewrite or drop the underlying conversation. A group is a maximal uninterrupted
stretch of thoughts and tool calls, including singletons, unfinished calls, edits and generic calls. Inner exploration
grouping still follows its narrower rules. Tool update and finish events amend a drawer where it started. They neither
append work nor move earlier work past an answer or a later prompt.

- End a stretch at every prompt (including steering and recordings), reply block, permission record, notice, loss,
  Restart separator, turn start or finish, or exit. Keep hidden notices as boundaries. Pending asks live separately from
  items and stay exactly actionable, including through a trim. Never put an approval, its resolution, a warning, the
  earlier-history marker or a user-facing error inside work. Keep queued and sending rows separate.
- Today's ACP reply chunks have no reliable progress phase. Keep **every** reply block in order with its own Markdown,
  table behavior and age, even short commentary. Never guess from wording, position or another reply following.
  [ACP evidence](#what-the-transcript-can-show) and the [integration constraints](#constraints-for-every-plan) apply. If
  a future harness explicitly marks progress, show it live, then fold it in order on normal completion only. Keep it
  visible on interruption. Preserve each side's explicit choices if joining them would hide inspected detail.
- One normal complete group takes the turn duration. If text or another boundary splits the work, keep local counts and
  local failures on each header and add a single explicitly labelled `Turn 48s` to the last group of that turn. Never
  attach time to another turn, use a segment's span as turn time or repeat a failure on every group. With no reliable
  association or no valid time keep counts. A late start outside a turn gets no turn time. Never revive a closed turn.
  Keep separate stops and prompt-only exchanges intelligible.
- Use structural start/end boundaries and matching turn identity, not the last known thought key. Retain enough identity
  locally to pair the currently unlabelled start marker with its end. A new start without the expected end leaves the
  old counts. Don't pair a mismatched finish. Treat a gap as a cut. Invalidate stale activity and turn time on lost
  continuity, including uncertainty without a visible gap. Don't synthesize a failure for a missing finish or a locally
  retired call. Preserve the existing omitted-output marker. Counts describe retained calls in that segment only. Mark a
  cut leading segment `partial` and keep its counts. Never assign an unowned prefix to a later prompt from the
  snapshot's current turn. Keep a known pinned elapsed time across mere trimming.

#### Expected differences on Antigravity

The reference shows what richer signals buy us. For its exact mid-turn commentary, keep the message outside even after
completion, split the work there and use generic tool counts without a roster. Compare the one-row target with an ACP
trace that omits that message. Also stage this split trace. A thought, three reads and a failed command precede some
unmarked text. A permission decision follows, then a new command and an answer. While the request waits, only the first
group and text are in history and the exact request stays above the editor. After approval the live second header says
`1 command`. After a normal end the order is:

```text
▸ 3 reads · 1 command · 1 failed
● The build record is newer than the queue.
  [existing permission decision row]
▸ 1 command · Turn 48s
● Nothing is blocked.
```

Only a retained matching start and an uncut turn with one group qualify for `Worked for`. When a cut removes the start,
retain counts. If the finish still carries a valid span and the association is certain, use the explicit `Turn` suffix
on the last known segment. Don't reconstruct missing times on replay. At a normal end with a call still open, add
`N unfinished` on its own group until a finish or retirement. That describes missing completion, never proof of current
activity. Don't show it across lost continuity. A late outcome updates the original segment, without restarting the
clock or changing the stop.

#### Counting and inspection

Use the supervisor's stream identity and typed fields only. Count distinct calls, including a running one, once each.
Show reads, searches, commands and remaining tool calls in that order, skipping zeroes and using singulars. Map `Read`,
`Search`, `Execute` directly. Fetch, think tools, edit, move, delete and Other belong to the last bucket. A thought
delta isn't a tool. Classify by the call, never by parsing shell text. The completed suffix names commands only when all
failures are commands, otherwise use `1 failed call` or `N failed calls`.

A confirmed Failed outcome contributes once, as would a documented nonzero exit if available. Completed Execute
currently has no exit field. Refusal and cancellation alone add no failure. Keep their evidence and existing drawer
defaults, with the permission decision or abnormal stop visible separately. Failed is a subset of total calls. Respect
existing refusal precedence for drawer state regardless of whether the rejection preceded the start. Exclude a known
rejection from the failure count even if the harness reports Failed. Reevaluate on a late rejection. If the rejection
evidence has been lost on replay, use the surviving outcome.

Use a per-run lookup from stream ID to retained call occurrences. Keep every drawer available. Repeated starts of an
unfinished call share one contribution at its first retained occurrence, using the latest report for status. Recompute
affected counts on correction, including late failures after the next prompt. Don't double count a repeated finish.
Partition across Restart. For legacy collisions keep distinct closed-then-reused occurrences, use existing update
routing and match choices newest first. Don't claim certainty beyond the accepted identity limitations. A stretch
containing only duplicate reports can say `Tool details` without counting them twice. If the original falls out, the
first surviving report takes over. A finish without a retained call creates no phantom row.

#### Layout, state and checks

- In `Transcript::layout`, compute outer membership before the existing `stretch` and drawer pass. Reuse that pass
  within open ranges only. Let the same projection drive counted rows, fold deltas and trim accounting. The current
  single heading in the item positions needs to distinguish outer heading, inner heading and drawer rows. Skip hidden
  body layout. Keep membership linear in retained items per rebuild, never scan history per call or spinner tick. In
  `refresh_rows` compare the derived header including its choice, counts, failure and unfinished state, partial marker
  and frozen duration. A later item can change the first row even when its first member is unchanged. Don't let timing
  normalization mask the transition. Test a late failure with no change to that first member.
- Give the outer fold its own key and occurrence-specific target. Use surviving member choices separate from `groups`,
  drawer folds and full-body folds. Carry explicit choices onto appended members, through local trim and over snapshot
  rebuild by matched stream IDs and stable thought keys (turn number, start, ordinal). Local occurrence tokens don't
  survive replay. Don't transfer a thought choice to an unrelated orphan after a cut. Split at conflicting explicit
  choices. Prune discarded membership with the bounded model. Preserve choices on reattach in the same view, without
  introducing persistence across app restarts.
- Account for both levels in `SinceDraw`, `affected_run`, `refold`, live finish, refusal, trim and replay paths. Track
  the first surviving visible row and pixel inset, including table headings. If a collapse removes the anchor, keep the
  reader near the surviving header. Count newly appended visible rows once. Changing a label, opening or closing details
  and settling a turn add no unread rows. Never charge a replay twice. Invalidate stale hit targets and selection when
  rows change.
- **Opening work suspends following.** Hold the clicked header at its current pixel inset where possible, then let the
  reader scroll freely. In `follow_tail` distinguish inspection from ordinary scrollback. During inspection a layout
  clamp or short transcript fitting exactly mustn't resume following. Resume on End, the new-lines pill, sending, or
  deliberate scrolling down to the bottom, even if the group stays open. Closing the inspected group restores ordinary
  follow rules including bottom clamp. Don't jump from earlier history. Clear stale inspection on group removal. Verify
  a short group growing past the viewport and a tall group opened at the bottom.
- In `view.rs` and `grid.rs` use the existing click filter and hover help. As for the inner group, don't add tab stops
  (R-7Q1B1). Expose expanded state, full counts, failure text and known timing to assistive technology. Preserve editor
  focus and keyboard scrolling, distinguish a click from selection, and use normal escaped host text for all details.
  Copy the whole untruncated summary row with displayed timing, never hidden bodies. Keep the amber suffix readable at
  320 px and maximum text size. Shorten counts to a total first, ellipsize the label next and shorten the suffix to
  `N failed` if needed. Don't rely on color alone.
- Reconcile `CONTRACT/direct-agents.md` (R-P2FZ3 and R-3WY57), the GUI direct-agent CONTRACT (R-F20D9) and INTERNALS
  (R-W4Y0S, R-Q76YA, R-9AFFA, R-NZ6AQ), including summaries and enforcement links. Review the keyboard, accessibility,
  timing, plan and history rules and existing tests that assume top-level drawers or a normal footer. Exercise the
  original assertions inside an open group. Keep explicit tests for the new default.

#### Evidence required for completion

1. Compare the paused links above against the actual GPUI renderer before and after at 1020×700 and 320×420 pane sizes
   (the latter in the minimum window). Include both appearances and a narrow high-zoom check. Exercise a real transition
   sequence with fake events as well as isolated frames. Show the prompt, activity, answer and editor together. Record
   the frame locations and supported differences in the report. Passing goldens alone won't do.
2. Replay the single-answer example with 15 reads in several bursts, thoughts between them, four commands including one
   failure followed by a retry and unknown exits, and two generic calls. Expect one header, one amber failure, no stray
   call rows and one frozen time. Repeat with interleaved ACP text and verify every block survives. Check a no-tool
   answer, thought only, a missing duration, mixed failures, empty tools, edits and each abnormal stop.
3. At Retry open the work, close the failed drawer, open a read and leave the group open. Finish, reattach, close and
   reopen. Check every choice. Repeat with nested full output, competing choices, a cut through the first member, a
   repeated start on either side of a prompt, late finish, lost output, reused legacy IDs and Restart with repeated turn
   numbers. Compare live, snapshot plus tail and rebuilt rows for the same evidence.
4. Test permission before start and late rejection, active draft and voice, an approval during a large trim, scrolling
   above live work, selection and copy, links and a panned sticky table after expansion. Measure the closed path with
   hundreds of calls and a near-limit transcript against the baseline. Confirm hidden output isn't laid out, idle ticks
   don't rebuild membership and expansion adds no nested scroll. Leave the
   [general CPU work](#redraw-cpu-on-long-conversations) separate. Use deterministic tests. Live harness checks still
   need opt-in.

### Command folding

These are the earlier defaults. [Compact work groups](#compact-work-groups) supersede the running-open default inside
the group. Keep these outcome and evidence rules.

**2026-12-22.** In RC.9 a short question left several screens of command output between the prompt and the answer.
Antigravity can report a completed tool without a documented process exit code. Each such command stayed open with up to
12 lines of output. This decision supersedes the expanded default in the audit and earlier reviews below.

- Keep a command open while it runs. Once the tool reports completion, fold it to one line. Show the command, duration
  and output count where available. When the exit code is missing, show `exit unknown` without a success mark. Only a
  documented zero exit with successful completion warrants a success indication.
- Keep reported failures, nonzero exits, refusals and cancellations open. Missing completion evidence after a gap
  doesn't count as completion. Never parse the title or output for status, even a line saying the command exited with
  code 0 (R-K9N6P).
- Manual choices win over these defaults. Keep the retained output available on expansion. Apply the same defaults on
  replay and preserve the reader's scroll position.

Update R-F20D9 with the implementation. Compare the Command stage with compact output on and off in the
[animated example](https://snippets.scode.org/s/turn-spinners/). Include several long completed commands without exit
codes followed by a reported failure in the desktop comparison. Only the failure should start expanded.

### Repeated subagent calls

This earlier proposal concerns detail inside an open group. The outer row counts all retained calls across thoughts.
Leave the extra grouping of empty calls inside details for later.

**2026-12-22.** A parallel review filled the pane with two runs of ten identical `tool Run invoke_subagent` rows, each
showing `0:00` and no detail. Keep the thinking update between the runs so you can see when the agent decided to do more
work. Aim for this when both runs finish.

```text
▸ 10 calls · Run invoke_subagent
▸ thinking: Scaling verification across the remaining compliance shards…
▸ 10 calls · Run invoke_subagent
```

Count calls. One invocation can take several prompts (see [what the hooks add](#what-the-hooks-add)). Finishing the call
tells us nothing about how many children started or whether they're still working. Keep pinned child status separate.
Don't sum durations or show a row of zeroes.

**Proposed grouping rules**

- Fold two or more adjacent completed generic calls in one turn when their full titles are identical and nonempty and
  they have no body or locations. Compare the original titles before shortening and escape them for display. Count
  retained calls once each, regardless of updates. Never parse a title for a tool name or infer an outcome from it
  (R-K9N6P). This also handles a renamed tool. If the harness supplies a documented operation identity later, consider a
  friendlier label such as `10 subagent calls`.
- Leave singletons alone. Keep running, failed, refused, cancelled and uncertain calls separate. A different title, an
  approval, a thought, any other intervening row or a history gap breaks the run. Keep actionable details visible.
- Reuse the read/search group interaction. Opening the count shows each original call with its own duration and drawer.
  Preserve manual choices and the reader's place as calls finish, history trims or the viewer reattaches. Check the
  example above live and on replay, then fail a call in the middle and verify it stays visible.

R-P2FZ3 currently limits grouping to reads and searches. Update it and R-F20D9 alongside the behavior, preserving
R-W4Y0S. Check the reported shape against the retained call fields before settling the empty-detail test. If a row only
looks empty because the view omits something, account for that explicitly before grouping it.

### Pinned turn spinner

**2026-12-22.** Use [option A, pinned above the editor](https://snippets.scode.org/s/turn-spinners/). In RC.9, the pane
can look idle both immediately after Enter and after a thinking update. Keep one compact line outside the scrolling
transcript with a teal dot spinner, the current action and elapsed turn time when known. Use this line for the running
turn's existing header information, including plan progress. Don't repeat the action or clock at the top of the pane.

- Show the spinner with “Sending” as soon as the user submits an idle prompt. Hand off to the running turn without a
  blank interval. A queued prompt doesn't start a new clock or replace the current activity.
- Keep the spinner moving between events, including while a thought is folded, while a tool runs and while reading
  earlier output. Animate locally without adding transcript rows, moving the scroll position or announcing every frame.
  With reduced motion, keep the label and clock visible with a static indicator.
- When the turn needs an answer, replace the spinner with a steady waiting indicator. Keep the request, voice controls
  and draft accessible. Resume motion when work continues. Stop on rejection, completion, cancellation, failure or
  disconnect. On reconnect show activity only from current state.

Reconcile the sticky header in `CONTRACT/direct-agents.md` and R-F20D9 with this placement during implementation. Check
motion in the running desktop pane. Hold back the first update, pause again after a thought and scroll a long command
offscreen. A still image can't establish that the indicator keeps moving.

### Elapsed time beside the spinner

**Decision.** The right-aligned turn clock is too easy to miss. Move that same total immediately after the status. After
five seconds also show how long the selected tool call has been open. This is the one change to the pinned line in the
[work group reference](https://snippets.scode.org/s/farhelm-work-groups/). It overrides the clock placement and spelling
in both animations. The [work group plan](#compact-work-groups) still governs the transcript.

#### Target frames

Read each line as a separate frame of the one line above the editor. Put the turn total immediately after Working in
quieter legible text. During an approval label it explicitly as turn time. Keep it out of the flexible action title. No
duplicate clock at the right edge.

```text
⠋ Sending
⠙ Working (0s)
⠹ Working (12s) · Thinking
⠸ Working (1m 5s) · run cargo test
⠼ Working (1m 6s) · run cargo test (6s)
⠴ Working (1m 38s) · run cargo test (38s) (+2 more) · plan 3/7
◆ Waiting for your answer · turn 1m 42s · plan 3/7
⠦ Working (2m 5s) · run cargo test (1m 5s) · plan 3/7
● Ready
```

- Use the existing phase priority, dot motion and reduced-motion indicator. Always show the known total on the ready
  agent's open turn, including plain Working, Thinking, tools and permission waits. Start at the actual turn start.
  Include waits and parallel work once. A queued prompt doesn't reset it. Sending has no clock. A permission request
  between turns keeps its own ask-bar wait and has no turn total. Preserve setup, disconnect, exit and recovery states.
  Remove both live times when the turn ends.
- For Thinking and tools, prefix the existing action with `Working (total) · `. Follow the selected tool title
  immediately with the optional call time, then the parallel count and plan. If the total is unavailable use
  `Working · run …`. Never put an unlabeled call time in the total's position. With no action omit the separator. Omit
  the entire turn-time field if unknown, including the word “turn” while waiting. Keep the spinner, status, total and
  action together on the left.
- Format both durations as whole seconds, floored, with unit letters, single spaces, no padding and no wrapping. Use
  `0s`, `59s`, `1m 0s`, `1m 5s`, `1h 0m 0s`, `1h 0m 5s`, `1h 2m 3s`, `25h 0m 0s`. Keep lower units. Keep this formatter
  local to the pinned line. Leave transcript durations, age hovers, drawers, approval waits, voice and other clocks as
  specified elsewhere. No new hover, breakdown, estimates of inference time or counters.
- Show the optional suffix when the displayed whole seconds exceed five. At 5,999 ms omit it. At 6,000 ms show `(6s)` on
  the next draw. Use the selected unfinished call's original observed start. This includes time pending and awaiting
  approval. It isn't a measure of CPU time or proof of execution. Hide the action and its suffix while waiting for
  approval. On resumption recompute from the retained start. Don't time the label, individual output chunks, silence,
  Thinking or Working. Those states have no independent reliable start.

#### Data and rendering

Plan this in the same sitting as compact work groups, as a separate small plan after that one if both are pending. They
touch the same view and contracts. No dependency on new harness support. One implementation PR should cover the UI,
rules, tests, visual evidence and changelog. Keep this desktop-only.

1. In `crates/gui/farhelm-gui/src/direct_agent/transcript.rs`, reuse `Transcript::operation` unchanged for selection.
   Expose the chosen `ToolCall`'s optional start through a narrow accessor. No extra scan or activity history. Repeated
   reports and title changes keep the start. A newer report can switch the selected call. Recompute immediately, even
   for identical titles. The suffix can jump or disappear as parallel calls exchange priority. Never hold the old timer
   beside a new selection or change which action is reported to stabilize the clock. When it finishes, the next selected
   call uses its own start. A call carried across prompts can be older than the current turn. Never clamp its age to the
   turn or sum concurrent calls.
2. In `view.rs`, share the underlying elapsed duration calculation with `elapsed` and `running_for` before formatting.
   Use one frame's `drawn_at` and the existing live-stream gate. Omit missing or zero starts and invalid viewer time. A
   future start saturates at zero. On replay use only retained observations. Never start a timer at attach. Honor
   `OutputLost`, `TurnUncertain` and gap handling. A fresh update can restore a tool label without restoring its lost
   start. Keep an uncertain turn total absent. A new independently dated tool after loss may show its own age if the
   drawer can. A call first seen complete has no live suffix.
3. Carry distinct status, action, total, optional call age, other-call count and plan through `ActivityLine`,
   `activity_state` and `activity_line`. Keep host strings escaped and separate from app text. Give each visible time a
   separate on-demand accessible label identifying turn or current tool and its value. Preserve the stable parent name,
   turn number, full action and counts. Never announce ticks or disturb editor focus or approval guards.
4. Use the existing single shared seconds subscription. A selected dated call needs it even **before** the threshold
   when the turn is uncertain and its drawer is hidden. Don't rely on spinner pulses or visible drawer rows for that
   tick. Keep normal hidden, parked, retired and reactivation behavior. No new timer, transcript generation change,
   layout of hidden output, scroll movement or unread increment per tick.
5. In the current-frame width calculation reserve the status, total, other-call count, plan and a readable action
   prefix. Ellipsize a long title within its slot. If necessary shorten tool mode to `⠹ (1m 5s) · run … (6s)` or waiting
   to `◆ Waiting · turn 1m 42s`. Keep the full accessible name. Omit the optional call age only after that, before using
   the existing bounded text-size fallback. Budget the widest digits within the current units when choosing a variant so
   every change of seconds doesn't toggle the layout. Use actual text without padding. Keep a single fixed-height line
   and the total near the indicator at 320 px. Measure the rendered suffixes including spaces, hour transitions and
   separators. Don't let the time clip behind a long host title.

Reconcile the pinned-line wording in `CONTRACT/direct-agents.md` (R-P2FZ3, R-3WY57) and the direct-agent GUI contract
(R-F20D9, including its clock-format rule). Keep the timing evidence, freshness, ticker and accessibility contracts.
Update the corresponding summaries and enforcement links with the behavior. No protocol changes or new provider
assumptions.

#### Acceptance checks

- With a controlled clock check the exact frames above, the five-second boundary on both sides, exact minutes, hours,
  multi-day totals, future and absent starts. Check seconds continue without events with the group closed and reduced
  motion on. Verify no extra subscription, announcements or transcript invalidation.
- Exercise two parallel same-title calls, a repeated start, body and title updates, a selected call finishing, approval
  and withdrawal inside and between turns, steering, a carried call older than the turn, loss followed by an update and
  a new call, trimmed snapshots, live reattach, hidden view returning, Restart and every terminal state. Assert which
  times disappear as well as which survive.
- In `tests.rs`, replace the right-edge and colon assertions in
  `the_activity_line_reserves_room_for_the_count_clock_and_plan` with adjacency and non-overlap checks. Update
  `elapsed_work_and_reply_age_are_readable_without_announcing_ticks` for the new pinned label only. Verify both clock
  labels with an open tool drawer, a one-hour wait with plan progress and the 59–61s transition at the fit boundary.
  Compare the real rendered pane before and after at 1020 and 320 px, normal and maximum text sizes. Assert the total
  sits immediately after the status even at wide widths. Check plan and parallel counts, long and wide host text, empty
  titles, visibility at threshold, resizing, waiting with a draft and recording, and both work group fold states. Record
  frames and transition evidence in the report. Use synthetic events, no paid turns.

### Redraw CPU on long conversations

**2026-12-22 (added during `direct-agent-pinned-spinner` review, updated during `direct-agent-reply-tables` review).**
Every 4 Hz redraw currently rebuilds the entire direct-agent conversation, even for content scrolled out of view.
Measurements during `direct-agent-pinned-spinner` (in an optimized build with debug checks on) put the main thread at
72% of a core at 400 entries and 98% at about 8,000 entries even without moving dots — which also forced the spinner
down from 10 Hz to 4 Hz. Measurements during `direct-agent-reply-tables` (optimized build, rough under host load) showed
that Markdown tables amplify this by roughly 3× compared to the same text without a table: one redraw took ~26 ms for a
40-row table (8 ms plain text), ~129 ms for 200 rows (44 ms plain text), ~0.86 s for 2,000 rows (0.27 s plain text), and
~0.58 s for a mostly empty 512-column × 2,000-row table. Because the whole conversation redraws whenever anything
changes (including the 4 Hz spinner), a table stays that expensive for as long as it remains in the conversation even
after you scroll past it — causing scrolling stutter at hundreds of rows and falling behind during turns at thousands.
Rendering a single conversation should not consume that much CPU. Keep this inside the effort so we design a real
architectural fix for direct-agent conversation redraws (covering both long plain transcripts and large tables, while
preserving screen-reader accessibility rather than dropping it behind a naive cache wrapper).

#### Render only the rows in reach

**Decision for planning, 2026-12-24.** A spinner tick above the editor shouldn't build thousands of rows of old output.
Scrolling into the middle of a table should cost about the same whether the table has 200 rows or 2,000. Keep every
retained row available for reading, selection, copying, keyboard navigation and assistive technology. No change to what
fits in history, what counts as a new line, the 4 Hz pulse, the transcript's appearance or the harness. Leave the
separate desktop idle CPU and fleet work alone.

Plan this in the same sitting as [adaptive sizing](#adaptive-table-widths). Give rendering its own plan after sizing and
[the compact prompt](#bottom-aligned-conversation-and-compact-prompt)
([#6101](https://github.com/scode/farhelm/pull/6101/changes)) where still outstanding. All three touch the geometry used
to hold the reader in place. Take the leading gap from the actual layout once. Keep the offset recorder after GPUI's
clamp and the half-pixel jitter guard. Keep one TODO through the last comparison. Split the work into the reviewable
changes below. Each must leave a working pane.

**Evidence and limits.** The second Linux experiment on b91e3dd7 used a GPUI test window, real text, a 320 px pane
height and four columns at 168 cells. For 9, 40, 200 and 2,000 rows the median warm redraw took about 5, 20, 76 and 997
ms. Forcing different widths took 11, 42, 171 and 1,991 ms. The latter ran the table layout twice while the former ran
it once. The cached sizing step took 0.06 to 0.07 ms per pass. Appending one row to tables starting at 9, 40 and 200
rows took about 8, 23 and 86 ms with stable widths and 17, 43 and 175 ms with changed widths. These include settling the
test window and checking it. The GUI crate was unoptimized and the dependencies at opt-level 1. Don't compare those
numbers to a release or infer GPU time from them.

A separate geometry prototype compared a prefix sum index against a full walk for 5,000 seeded fractional viewport
queries with height changes, appends, front trims and a changing pinned inset. Also check exact edges, an empty document
and a row taller than the viewport. With a 720 px viewport and one viewport of extra rows on either side, 1,001
positions in each of 200, 2,000 and 8,000 rows needed at most 41 body rows (repeat five at 24.5 px then four at 98.5
px). At 18.5 px per plain line the peak was 118. These are counts with known heights. They say nothing about shaping
cost, GPUI rounding or the accessibility tree. A jump to the opposite end can miss the entire previous range even with
that much extra room.

##### 1. Establish the comparison and separate the work

Use a fake session and the existing real-text GUI harness in `direct_agent/tests`. Keep the current full walk available
to tests as a reference. Compare identical events, window sizes, font, scale, build, accessibility state and initial
scroll positions. Capture a reference trace before changing behavior. Add test-only counters to the paths below. Count
per presented update as well as per pass, including any follow-up frames. A test that only reads a driver frame can
itself cause a redraw. Sample counters before inspection.

- On a generation change `DirectAgentView::refresh_rows` calls `Transcript::layout`, compares the old rows and reuses
  sentences at unchanged indices. Count source items visited, reply bytes parsed, rows compared, new sentences and table
  measurements. A long streaming reply can be one item. Test it separately from many small replies. A closed group must
  continue to cost just its heading in row layout.
- Even on an unchanged generation `render` walks the cache for times, elements and link probes. `table_grids` visits
  tables, `table` constructs the entire body, `TableBlock` lays out, prepaints and paints every child, and
  `RowPlaces::read` rebuilds every interval from frame-local layout IDs. Count each stage, text shaping, cells, probes,
  semantic nodes, focus handles, retained bytes and invalidations. Include `Links` scans, `SinceDraw` survival and the
  work to update scroll bounds. Check both pulse-only and sidebar-driven frames.
- Run real pulse, age rollover, typing, pointer hover, scrolling, steady-width append and width-change traces. Don't
  rely on forced refresh alone. Hiding the dots leaves sidebar redraw, scrolling and appends. Splitting out a spinner
  entity alone won't fix those. Don't introduce a new timer or use GPUI view replay. See `src/cache.rs`, R-KDK16 and
  R-SQRTQ. Replay can lose roles, focus and actions, stale ages and help bounds.

##### 2. Make geometry independent of mounted elements

Start in shadow mode with all rows still present. Keep `RowCache` as the complete logical document. Track exact vertical
extents separately, including gaps, the distance to the next row, table tools, heading, body, rail, notices, local lines
and any top space in a short conversation. Account for each once. Keep offsets relative to the unscrolled origin.
Determine the first row whose bottom is strictly below the query and stop before a row starting at the bottom edge.
Check the result against today's `RowPlaces` on the same frame.

- Use compact runs of prose and one block per table with its own body index. Start with vectors of cumulative heights
  and binary search. Append incrementally, replace a changed suffix, rebuild on rare structural edits. If frequent edits
  above the viewport make suffix repair dominant, use a prefix sum tree with point updates as in the prototype. Keep row
  lookup by logical index. Never retain a GPUI layout ID between frames. Keep fractional positions, avoid per-row
  rounding and compare at fractional display scales.
- Seed exact advances from actual laid-out rows. For cold open, unknown room, global font or width change, or invalid
  geometry, allow the existing full measurement path. Scope a column change to the affected table. Measure new or
  changed rows in flow, recording explicit logical indices and spans of omitted rows. Reuse old heights only for
  matching content, occurrence, layout inputs and widths. Keep previous and next geometry distinct until the frame
  commits. Discard abandoned layouts. Never show a blank placeholder while measuring.
- Include effective text width, font metrics, scale, wrap style, folds, open destinations, quote indentation, timing
  gutter width and row spacing in invalidation. A clock can change the number of digits and cause a wrap. Index the rows
  with changing clocks and their next transitions when building the document. Preserve the shared clock subscription and
  visible ages even when most of those rows are absent. A pan, highlight or pulse alone changes no height. Retire
  per-occurrence state on trim, replacement, snapshot, clear and teardown. Reused indices, equal lengths and identical
  table text are insufficient evidence of identity.
- Keep `follow_tail`, `SinceDraw::survivor` and the prepaint correction before the scroller as the owners of following
  and anchoring (R-Q76YA). Preserve the old readable row and pixel inset below the pinned heading, substituting the
  surviving heading on collapse. Apply the heading delta once. Don't mistake correction for user scrolling. Preserve the
  inspection exception, trim marker, snapshot rebase and pending delimiter rules. Compare exact offsets, maximum and
  pill count through short-to-overflow transitions in both directions.

##### 3. Limit table body work, then apply the same rule to prose

Keep the single tracked vertical scroller, keyboard region and definite height chain (R-5BHQ2). A GPUI list with each
table as one item would still construct a whole tall table when only its middle is visible. A second vertical scroller
inside a table breaks wheel and page behavior. Use the same row constructors for the full and reduced paths.

1. First keep the real table shell, tools, focus handles, heading and rail at their full logical positions. Represent
   contiguous offscreen body spans by their exact combined height with no hitbox, semantics or focus. Build actual rows
   for the viewport plus at most one viewport above and below to start. Keep sparse data sparse. Preserve row indices,
   striping and one heading. Reuse the existing push-off, quarter-height cutoff, masking and scrollbar calculations
   against the entire block. A table wholly above the pane needs no body elements. Keep its widths and pan offset. No
   horizontal virtualization in this change.
2. Choose the range for the current scroll target including tail jumps, focus reveal and anchor correction. Probe Home,
   End, thumb jumps and large wheel deltas first. If the target cannot be known before layout, use full traversal on
   uncertain frames. For large jumps that escape during prepaint, use a body element of known height that realizes the
   intersecting rows at their final absolute positions in that same pass. See GPUI's `list.rs` use of `layout_as_root`
   and `prepaint_at`. Verify inherited style, IDs, mask and offsets. Don't depend on yesterday's viewport plus overscan
   or schedule a second frame to fill a hole. Prove same-frame coverage before enabling omission. If the late path
   cannot safely construct the controls, retain full layout for that operation and record its frequency.
3. Extend the verified mechanism to runs of ordinary rows, including open drawers, long replies and code. Keep actual
   Tab stops mounted in order, including Copy table before its pan stop and Transcript after the controls (R-7Q1B1).
   Keep the focused element and outstanding reveals reachable. Measure many small tables separately since retaining one
   shell per table still costs work. Never drop the editor, new-lines pill, question, approval, queued prompt or voice
   controls into the row window.
4. Decouple iteration from `row_links.len()`. Replace dense frame probes with a sparse index keyed by current logical
   row and occurrence. Audit `Links::drawn`, `row_drawn`, hover scans, press/release, deferred file checks and
   disclosure placement. Keep complete targets in the model. Publish only current, clipped hit geometry. A stale
   callback must match both the drawn occurrence and the current target. Withdraw a lost hover or press, block clicks
   through the pinned heading and require pointer motion after reflow. No file check because a row merely entered
   overscan. Select and copy by logical range through unmounted rows, preserving the existing invalidation rules,
   metadata and hidden destinations (R-NZ6AQ, R-NFHM0, R-Z6HX9).

##### 4. Preserve offscreen reading from the first change

Test this before step 3 ships. R-PW8TS requires every value in reading order, even outside the view. GPUI rebuilds the
accessibility tree each active frame. `A11ySubtreeBuilder::push_child` adds leaves. It doesn't supply an arbitrary
nested table with actions. The screen reader must never have to scroll to discover a row.

- Keep full rendering whenever `Window::is_a11y_active()` is true initially or becomes true. Check it each frame,
  including the activation redraw. Don't substitute `is_a11y_enabled()`. Force and exercise both paths in the harness,
  including a late activation with the middle of a table visible. Compare the first delivered active tree with full
  rendering, then again after pulse, pan, focus, reflow and hiding the view. Verify reading order, role, row and column
  indices, empty values, titled cells, one header, names, actions and focus. Include an open destination and an inert
  surface. Check actual platform activation on Linux and macOS. Don't disable accessibility in production or rely solely
  on a driver that always activates it.
- Check the agent bridge independently. `test_support::frame` turns on `Window::driver_enabled()` for the rest of that
  window and requests another draw. Preserve full driver inspection where needed. Use separate windows and counters to
  prove the ordinary path ran, and exercise the reduced path with driver capture under a test-only override for visible
  output comparisons. Check late accessibility with `simulate_accessibility_activation` and the actual tree, not just
  driver labels.
- Measure active cost separately. Try lightweight offscreen rows at their measured bounds using the same stable element
  IDs, roles and names, omitting probes and visual text layout only where action and focus behavior are proven
  equivalent. Keep real controls where needed. Reject duplicate trees, identity changes when scrolled into view or any
  missing action. If parity isn't demonstrated, retain the full active path and report its cost. An upstream
  accessibility change or a weaker reading contract needs a separate decision.

##### 5. Check streaming and decide what remains

Keep the stable-generation path free of full row walks, including allocation of empty probes and positions. Measure the
changed-generation path separately. If unchanged history still dominates typical appends, reuse sealed reply fragments
and their positions, retaining the open Markdown block and its parsing context. Reparse from the earliest affected
boundary, including the line before a possible delimiter and any open fence, quote or regrouped work. Leave the full
rebuild for ambiguous edits, trim, loss and snapshots. Compare every prefix against full `Transcript::layout` before
enabling incremental reuse. Never change grouping or selection semantics to make reuse easier. Keep a larger incremental
Markdown rewrite conditional on measured need.

**Acceptance and handoff.** Use reference and candidate on the same build settings and fixtures. Keep only the reference
needed by tests and safe fallback. No production switch. Report median and p95 update time, main-thread CPU, peak memory
and counts by phase. Separate first attach, warm changes, resize, final table settlement and reconnect. Repeat after
scrolling the large table entirely away. Record active accessibility separately.

- Cover 400 and 8,000 plain entries, a single long reply, 40, 200 and 2,000 four-column rows, 512 headings over 2,000
  one-cell rows, many small tables, two tall tables separated by prose, and one enormous wrapped cell. Include the
  adaptive sizing example, a late wide glyph, folds, trims, repeated snapshots and a hidden session receiving events. A
  giant cell can still dominate one frame. Don't silently clip it or allocate missing cells.
- With stable metrics and inactive accessibility, require warm pulse and ordinary scroll to build at most the viewport,
  bounded overscan and enumerated controls or dirty rows. Assert this with counters, including zero body builds for a
  distant table. No unchanged source parsing on a pulse. Appending a fitting row must not rebuild all prior visual rows.
  Verify bounded retained state after repeated traversal and trim. Aim for at least a fivefold reduction on the
  2,000-row warm case and no material regression on short replies. Investigate misses before expanding scope. Keep
  wall-clock targets out of CI.
- Run the existing direct-agent table, work, link, selection, keyboard, timing and follow tests. Compare randomized
  traces to the full path, including jumps during a width change, reverse page travel, fractional scales, rapid typing,
  opening a group while following, disclosure under a resting pointer and loss during selection. Require identical
  visible content, copy bytes, logical counts, hit targets, tab sequence and focus. Check anchor drift within one
  physical pixel without accumulation. Record continuous scrolling through both tables and compare frames at the
  boundaries. Preserve the current test oracles for offscreen semantics.
- If cold remeasurement, active accessibility, many shells or very large single rows still dominate, report each
  separately with evidence and propose the next increment here. Don't quietly trade them for approximate scroll extent,
  shorter retention or reduced functionality. Update the owning specs and evidence with each step.

### How to judge the result

For the original layout, save fixed reference frames from Prompt, Thinking, Approval, Voice + approval, Failure, Edit
and Reply. Use the command folding defaults above. Antigravity shows only available edit details and has no pinned
children. Identify any required changes to the transcript defaults and startup rules (R-F20D9, R-0STE1) before
execution.

Start the layout plan with reproducible scenes in the real desktop renderer using synthetic data. Capture the current
pane before changing it. Reuse the scenes across plans and for future visual regression checks.

1. Recreate the reported case. A typed “Testing, testing.” gets a short reply after a long thought and two reads. A
   voice prompt follows, then a read of a deeply nested WAV and a reply containing a Markdown file link and quote.
   Include the routine session update. At a glance the reader should find both prompts and answers. Expand the audio row
   and verify that the original instruction and path are still available.
2. Recreate the mock's busy turn with supported events. Capture thinking, overlapping tools, grouped reads, an approval
   with a draft and recording, a failed command, an edit and the final reply. Check the transition back to idle, a
   reconnect and the aged reply. Look for jumps, clipping and controls obscuring the conversation.

Each plan must show the affected scenes before and after alongside the reference frames at comparable pane widths.
Include a normal window and the 720×560 minimum. Inspect the rendered result for hierarchy, contrast, spacing and
density. Exercise transitions in the app with a simulated agent. Stage recording states for screenshots and reserve real
microphone checks for macOS. Record the comparison, where to see the images and deliberate differences in the report. A
passing layout test or an updated screenshot baseline alone cannot establish visual fidelity.

Check the remaining live behavior with opt-in as described below.

## What the turn should feel like

- Keep the flat terminal layout, local editor and streaming replies. Show the current operation on the
  [pinned line](#pinned-turn-spinner). Prefer a concrete action over an older progress report. Only say “Thinking” when
  reported. Fall back to “Working” when that is all we know. Show plan progress when supplied.
- Default to [compact work groups](#compact-work-groups). Inside, group consecutive reads and searches. On expansion,
  show live command output and small diffs inline. Keep the command, paths and available details accessible. Respect
  manual folds, selection, copying and scrolling back through output.
- Show reply age by default, with exact local time on hover. Distinguish that from elapsed turn, operation, subagent and
  approval wait times. Freeze durations on completion. Include waits in turn time and count parallel work once. Preserve
  timestamps across reattachment. Omit unavailable times. Never date replayed history by when it was loaded.
- Pin active subagents above the prompt. Give each a stable row with the assignment, latest known action, state and
  elapsed time where available. If space runs out, prioritize agents needing attention and offer the rest through a
  count. Keep confirmed background work visible after a parent reply. Leave a compact record at the delegation point
  only if the harness reliably links the two. With just a child ID and root, use a stable neutral label and record
  completion where reported. Never match by timing or order. No child transcript collection, polling, replay or
  drill-down.
- Keep the exact approval request and the draft visible together. Attribute a request only when its source is known.
  Keep voice controls above the editor without hiding approvals or pinned work. Coordinate with the separate voice
  dictation work, which owns when dictated text goes into a draft for review and when it can be sent automatically.

## Constraints for every plan

Apply R-K9N6P in INTERNALS.md. Cite the provider's documented contract for each dependency in the plan. Recheck the
versions and modes being targeted. Leave a feature out if it requires guessing. No Farhelm-generated summaries,
including calls to another model. Show progress or reasoning summaries supplied by the harness. Formatting a reported
action, counting reads and displaying elapsed time are fine.

Every plan, including work specific to one harness, must say what changes, if anything, when applied to
[Codex app-server](https://developers.openai.com/codex/app-server/) and the
[Claude Agent SDK](https://code.claude.com/docs/en/agent-sdk/typescript). For example, a Codex thread can outlive a
delegation call and a Claude task can report progress without a new assistant message. A harness might provide a stable
child identity without a role, or tool activity without a summary. Keep capability decisions in the harness integration
(R-48XTJ). Let shared UI consume the capabilities and the events actually supplied for this session. Support richer
features independently. Missing detail must neither disable unrelated features nor produce fake progress. After a gap,
distinguish unknown state from idle, success and failure.

## Evidence and open questions

In isolated trials with Antigravity CLI 1.6.1, the parent sent thought chunks and tools. The delegation tool finished in
about a tenth of a second while the child worked for roughly another twenty seconds. Even advertising the
[ACP subagents capability](https://agentclientprotocol.com/protocol/v1/subagents) yielded no child announcements. That
capability is optional. Never equate a successful spawn with a finished child, or use a parent reply to infer that
children stopped.

[Antigravity ACP hooks](https://antigravity.google/docs/ide/extensions/acp/) and the
[hook field reference](https://antigravity.google/docs/hooks/) are promising. A workspace hook saw separate conversation
IDs, a common root, child tool activity and a child Stop. The parent reported Stop with fullyIdle false. The apparent
link from the spawn result to the child ID was inside free text. Do not parse it. Can we identify children reliably
without pairing them to a specific assignment? Can we distinguish concurrent and nested work, reused children, stale
events after restart, and requests needing user input? Which facts survive reconnect? Keep optional activity reports
separate from authority to approve or control a session.

Check that any hook documentation applies to the CLI running in ACP mode. R-C30Z4 rules out persistent hooks, workspace
trust setup and a Settings switch. Keep the checkout untouched (R-GQKEJ). Alongside protocol permission requests
(R-CGZ9J), the [question design](#answer-questions-in-the-farhelm-interface) approves Waiting for blocking forms. Raise
other proposed exceptions with the maintainer before planning them.

## How far to plan

Plan the first usable Codex conversation next. The rest of this section records the original Antigravity sequence. The
later review decisions supersede it where they differ.

Start the first planning round with an audit of the existing Antigravity adapter against R-K9N6P. In particular, the
adapter cites observations or assumptions for mid-turn prompts (R-7SXR6), Guarded mode IDs and how to detect a
permission bypass. Check resume, configuration and instruction delivery too. Record evidence and gaps here. Bring
unsupported behavior to the maintainer before changing it. Don't build new work on those assumptions.

In the same sitting, plan the transcript and timing changes separately. Make work that depends on an audit finding wait
for its resolution, or leave that dependency out. Order the plans if they share rows or replay changes. Include the
approval and draft layout in the transcript work.

Voice layout changes must wait until voice dictation lands. If the dictation plan is still queued, put
`(after voice-dictated-prompts.md)` on the queue entry for any plan that changes the voice layout. Split that work out
if the rest of the transcript can land independently.

The subagent investigation can proceed independently. Both investigations deliver documented findings and open questions
in this brief for maintainer review. Neither authorizes changes to the adapter or hook setup.

Next, plan pinned rows for what the investigation establishes. If there's no documented way to identify active children,
keep the delegation call visible as a tool and bring the gap to the maintainer. Bring any new installation or
configuration requirement to the maintainer too.

With opt-in for live trials, reassess on a real Antigravity turn with parallel work, a failed command, an approval and a
reconnect. Check that a reader can tell what is current and what needs attention even when optional signals are missing.
Resolve material gaps with the maintainer before calling the experience ready. Then plan direct Codex launch,
interaction and recovery against the documented app-server interface, followed by the richer activity it can supply.
Revisit the split once the shared surface exists. Do not require Antigravity to match Codex.

## Direct Codex design ahead of the UI refresh

The original design dates to 2026-12-21. The 2026-12-24 sequence below sets the scope of the first implementation.
Update the product contract with the behavior in each PR. This brief doesn't amend other plans.

Decisions from the maintainer:

- Use the host's normal Codex setup. Defer sign-in and OAuth work in Farhelm.
- Enter steers an active turn immediately. The same turn and elapsed clock continue.
- Guarded keeps terminal Codex's automatic reviewer. Offer human review separately.
- Start fresh or resume a thread created by Farhelm's direct Codex driver. This supersedes the earlier decision to
  accept ordinary Codex IDs. No external import, terminal-to-direct conversion or thread browser. Keep child history,
  generated summaries and undocumented interfaces out of scope.
- Verify and use the documented experimental opt-in for manual review. Decline unclear grants.
- Warn and ask before resuming a thread with an active goal.
- While showing Waiting, protect confirmed background work from idle suspension and unconfirmed Restart.

See [what the Codex probes established](#what-the-codex-probes-established) for results against three releases. The
parts most likely to change the scope are [startup and project trust](#launch-and-authority),
[resume and goal consent](#opening-the-connection), [approval details](#requests-that-need-a-person) and
[which children we can see](#pinned-subagents-without-child-history). Settle those before promising parity with terminal
Codex. The [turn walkthrough](#one-turn-from-the-editor-to-completion) and
[recovery cases](#reconnection-cancellation-and-replacement) describe what the shared surface needs.

### Codex implementation sequence

Plan one stack through a usable experimental conversation. A user with a working Codex installation on the destination
should be able to pick **Codex (Farhelm)**, work there, leave and come back. The risky parts share one boundary. Until
we can tell which thread owns a prompt after a disconnect, we can't safely let someone send it. Keep the public choice
off through the intermediate PRs, including CLI, templates, inherited launches and agent requests. Use the real launch
path with a scripted peer in tests. Split PRs at the following boundaries.

1. **Prove the launch before extending the desktop.** Check the supported releases against the
   [launch probes](#launch-probes), including the gateway check below. Exercise the actual wrapper, environment, cwd,
   trust, existing instructions, sign-in and effective settings. Start with the host's normal provider, automatic-review
   Guarded and explicitly authorized YOLO. Reject unsupported settings up front, including a Farhelm endpoint that would
   otherwise silently fall back to the host account. Record the versions and the exact capability gaps. Bring back any
   required change to trust, billing, compatibility or where a prompt goes.
2. **Give the process and conversation distinct identities.** Implement the [owner map](#what-owns-what), private stdio
   connection and [storage changes](#storage-and-migration-checklist). Implement both fresh and restored drivers. Route
   by generation and root before projecting content. Keep child traffic out of the conversation even when it arrives
   first. Prove capture, cold persistence and supervisor adoption before enabling resume. Check the returned provider,
   sandbox, reviewer, model and effort before releasing any input, including a launch prompt. On a new root,
   [inject the instructions once](#instruction-delivery) and durably record success or disabled. Withhold the prompt on
   ambiguity.
3. **Deliver input once.** Land the [submission contract](#one-turn-from-the-editor-to-completion) across desktop, helm,
   supervisor and checkpoint together. Exercise start, steer, Queue, retract and interrupt with two viewers, a pending
   start and a lost reply. Make the viewer distinguish a local draft, a host-held entry and an uncertain write. Protect
   the user's next draft in all three cases. Include [next-turn settings](#models-effort-and-other-controls),
   [path attachments and recording races](#files-images-and-dictation) and the request cases below. Keep the other
   drivers' existing semantics.
4. **Project one conversation.** Land keyed item correction and the shared pane behavior below. Include ordinary text,
   Markdown, tools, failures, plan steps where supplied, reply ages and elapsed time. Exercise incremental delivery and
   bounded reattachment with the same fixture. A missing optional signal leaves no placeholder.
5. **Handle decisions and concurrent work.** Implement the request registry, supported questions, explicit safe refusals
   and [linked child rows](#pinned-subagents-without-child-history). Include the separate background-work check for both
   Restart and suspension. Test a child asking after the parent finishes. If the release can't establish ancestry or
   continued activity, explain the gap and apply the recovery rules below. Never infer idle from a finished parent or
   count a delegation as a running child.
6. **Exercise every way back in.** Implement [recovery and replacement](#reconnection-cancellation-and-replacement),
   including the goal warning and consent before resume, captured roots only and the atomic clear switch. Repeat the
   new-root instruction step before committing clear. Never reinject on resume. Test a crash on either side of the
   switch and the first prompt. Prove that a stale viewer can neither answer an old request nor send to the new root. No
   automatic fallback to a fresh conversation.
7. **Expose the choice last.** Verify the [acceptance cases](#what-to-settle-before-scheduling), including migration of
   old terminal launches, authorization through every entry point and a side-by-side Antigravity regression. Enable only
   the supported combinations. Default Guarded can ship with an explicit refusal for unsupported questions if the
   refusal reliably retires the request and explains the effect. Never widen the connection opt-in to get forms. Show a
   specific remedy for a missing capability. Leave existing sessions and the meaning of `codex` alone.

Keep the separate human reviewer choice in the design. Enable it only on evidence of complete grants and supported
decisions. If those checks fail, report the gap and leave that choice unavailable. Reassess explicit Farhelm endpoints,
native media, richer child coverage and usage displays independently after the first conversation. They depend on
provider isolation, modality or event evidence that the basic conversation can't establish. Keep the approved host
sign-in, goal consent and background protection rules throughout. No Claude implementation in this stack.

#### Fit with the shared pane

Host work can proceed independently of the [prompt](#bottom-aligned-conversation-and-compact-prompt),
[column sizing](#adaptive-table-widths) and [redraw work](#redraw-cpu-on-long-conversations). Order overlapping viewer
changes against the actual queue at planning time. Use the same pane whichever lands first. Recheck the combined result
when the other change lands. Don't fork the layout or change a queued plan through this brief.

- Show the effective Model, Effort and Permissions in the labelled prompt rule. Distinguish the reviewer within Guarded
  when selectable. Use the shared bottom alignment, caret, narrow-width priorities and draft recovery area. Keep the
  active turn's clock beside Working. Show the current tool's duration after six seconds. Preserve the original turn
  clock across a steer, a wait and reattachment. Never derive inference time by subtraction.
- In the [work group design](#compact-work-groups), a steer closes the current group just like a reply. It doesn't
  finish the turn. An ordinary failed tool increments the closed group's amber count. Show the open failure detail
  inside it. Keep an actionable decision outside, and a settled decision in sequence. Don't add a completion row when
  the work row carries the duration. Pin children above the activity line without pushing the editor around on each
  progress event. A command still running across a steer remains eligible for the activity line. Update duration and
  failure in its original group without changing folds. On normal completion show the total once, as `Turn 1m 05s` on
  the last of several groups or `Worked for 1m 05s` on a single intact group. Earlier groups retain counts. With the
  root idle and confirmed work still running, show Working with the background count and no root clock. Waiting takes
  priority. Keep each known child's time on its row.
- Give each mutable item a stable local key and a content revision in both live updates and snapshots. Apply a
  replacement atomically. Rebuild the affected Markdown blocks, table measurements and group counts. Invalidate cached
  row heights and accessible text even off screen. Reuse folds, horizontal offsets and selection only for surviving
  content, clamp offsets and preserve the reader's scroll anchor. Clear stale hit targets and copy ranges. A final
  replacement can remove a link, change the last table row or withdraw the whole preview. Test all three while scrolled
  back. Reset sizing decisions for a rewritten table. While streaming check readability and anchoring, since
  intermediate widths can depend on earlier rows. After final sizing compare live, reattached and freshly laid out
  output at two widths. No full transcript reflow per delta.

### Evidence and what still needs proving

Use the [app-server guide](https://learn.chatgpt.com/docs/app-server) for behavior and the CLI's published schema for
message shapes. At capture, `codex --version` was 0.179.0. Its default `codex app-server generate-json-schema` bundle
matched the
[release schema](https://github.com/openai/codex/blob/rust-v0.179.0/codex-rs/app-server-protocol/schema/json/codex_app_server_protocol.schemas.json)
byte for byte. The
[release notes for the protocol](https://github.com/openai/codex/blob/rust-v0.179.0/codex-rs/app-server/README.md) cover
live resume, managed approvals, trust and provider admission. Also check the
[configuration reference](https://learn.chatgpt.com/docs/config-file/config-reference) and
[CLI releases](https://github.com/openai/codex/releases).

I compared the default schemas at 0.174.0, 0.177.4 and 0.179.0. They agree on the presence of `expectedTurnId`,
`clientUserMessageId`, `excludeTurns`, child parent IDs, both collaboration item types and `localAudio`. That's a sample
across the support window (R-J5SR4), not proof of runtime delivery. Refresh it when planning. Generate again with
`--experimental` to identify gated fields. The CLI calls app-server experimental even though the interface is
documented. Default to `experimentalApi: false` except on verified manual-review connections. A generated type can still
carry an explicit experimental warning. Don't depend on it to make an ordinary session safe.

In particular, on 0.179.0 the default command approval schema omits `availableDecisions` and `additionalPermissions`,
even though the rolling guide discusses them. Child filters on `thread/list`, named permission profiles on start,
forcing history mode, collaboration-mode selection and managed human checkpoints also need special treatment. A field in
a newer build doesn't establish that an older build sends it. If a documented action can't be represented faithfully,
refuse that action and explain why. Don't parse an error sentence, output, display name, process listing or vendor
database to fill in the missing fact.

**2026-12-24 contract check.** The installed 0.180.0 default JSON bundle matched the
[tagged schema](https://github.com/openai/codex/blob/rust-v0.180.0/codex-rs/app-server-protocol/schema/json/codex_app_server_protocol.schemas.json)
byte for byte. Neither JSON export (with or without `--experimental`) showed the two command fields above.
`codex app-server generate-ts --experimental --out DIR` did include both in
`v2/CommandExecutionRequestApprovalParams.ts`. The ordinary TypeScript export omitted both. Both fields are optional
even in the experimental type. Compare both exports at each supported boundary and test an expanded request through the
real connection before enabling manual allows. The exports don't establish wire delivery. The 0.180.0 check didn't rerun
the earlier live probes. Treat file environment metadata as context only and any steer marker as a hint. Neither
authorizes access or changes a submission's target.

### What owns what

Keep terminal Codex intact. Add a distinct experimental structured launch, **Codex (Farhelm)**, with `codex-direct` as
its machine name. The existing `codex` selector still means the terminal. The user can have both open. They share model
families and the Codex mark. They don't share a running agent, a transcript or a way of finding a conversation.

| Owner                                                           | Work to plan                                                                                                                                                                                                                                                               |
| --------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `farhelm-proto` launch, launcher, session launch and agent kind | Add distinct durable launch and runtime identities. Update every exhaustive decision, built-in list, labels, capability, permission and model mapping. Old serialized Codex still means terminal. Validate new requests at both ends.                                      |
| Helm launch composition and agent requests                      | Resolve host, directory, checkout, wrapper, environment, permission and model choices once. Show the resolved values on the agent approval card. Keep host policy and authorization on the helm.                                                                           |
| Supervisor `agent_kind`, launch shim and service core           | Select a direct driver, construct the child and adopt it on supervisor restart. Keep the host process, launch generation, cleanup and session store authoritative. No screen reader, terminal injection, report pin, vendor-file locator or Farhelm-installed Codex hooks. |
| Supervisor `direct_agent`                                       | Add a sibling of the ACP driver behind `DirectAgentDriver`. Wire both `new_driver` and `restore_driver`. The driver consumes lines, viewer actions and supplied time and produces effects. No network or filesystem work in the reducer.                                   |
| Existing agent host and direct runtime                          | One private stdio child per session. Keep pipes, process ownership, journal, input positions, checkpoint writes, bounded transcript, status and viewer fan-out. No new agent-host wire or shared daemon assumed.                                                           |
| Direct stream and desktop                                       | Project typed items, controls, pending decisions and children into the existing pane. Preserve the terminal tab beside it, selection, copying, accessibility and key handling. Keep vendor JSON out of the GUI.                                                            |

Inventory all decisions reachable from `LaunchHarness::AntigravityAcp` **and** terminal Codex. The former finds
direct-only assumptions, the latter finds Codex-specific features a new variant could silently lose. Check
`crates/farhelm-supervisor/src/agent_kind/mod.rs` for the ownership map (R-48XTJ). Include launch search, keyboard
shortcuts, held selections, recents, templates, quick launches, settings, defaults, model refresh, marks, tooltips,
experimental notices and help. Exercise CLI list, create, initial prompt, `--conversation`, info, clone, inherited
spawn, Restart with, Replace, stop, delete and notifications. Remove hardcoded Antigravity wording from shared direct
surfaces. A command template can't declare a direct harness (R-YHNGN). Keep `farhelm agent prompt` disabled.

Check provisioning for local, SSH, sandbox and container destinations. Reuse the Codex installation, version and
endpoint policy. Don't require ACP, a second binary or a desktop-local Codex on behalf of a remote host. Shell tabs
remain ordinary PTYs. Preserve managed checkout setup, branch choice, launch approval, environment billing consent,
inheritance and idle suspension. A running turn, unanswered request or known active child must participate in the same
host lifecycle decisions as other work. Check those decisions separately from UI status.

### Launch and authority

1. Resolve the same session cwd, login environment, session variables, executable and wrapper prefix as a structured
   Codex launch. Preserve the destination's trust decision on every path (R-3WWNF, R-ZTZX0). A user asking to resume an
   ID grants no additional trust.
2. Target `codex --no-daemon app-server --listen stdio://` under that wrapper (R-RA9ED). No PTY, shared socket, remote
   app-server, arbitrary Custom flags or terminal resume arguments. Keep setup output off protocol stdout. Verify flag
   placement, paths with spaces, wrapper failures, cleanup on stop and no orphaned commands.
3. Use explicit documented start/resume fields for policy, cwd and model. Don't copy terminal hook or trust-bypass
   flags. Resolve trust and endpoint configuration before opening the thread. App-server rejects the terminal
   `--profile` mechanism. Use the documented, deprecated `-c` options only where supported, with the restrictions in
   [the launch probes](#launch-probes). Scope R-T7RS3's file handling to launches that accept profiles. A thread
   override applied after project configuration loads is too late to protect startup.
4. Test in fresh isolated homes with an untrusted project, a trusted project overriding settings, symlinked cwd,
   worktree, project hooks and managed requirements. The release guide's no-marker trust exception doesn't promise that
   starting inside a repository leaves trust unchanged. Verify both loaded settings **and** lasting side effects. Do not
   silently trust a checkout, suppress vendor checks or run a project hook before permission. If there is no supported
   way to honor the destination policy, block that launch path and bring the choice back.
5. For a configured Farhelm endpoint, preserve provider ID `farhelm`, tokenless behavior and the existing
   environment-only bearer reference. Never put a token into argv, a protocol trace, profile, error or snapshot. The
   rolling guide describes a mismatch error when the configured provider differs. The release README says the saved
   provider wins over the default. Before resuming, compare the provider from `thread/read` with the one the launch
   intends. Refuse a difference and name both. Check the result too. A provider mismatch, missing definition or policy
   conflict is a visible refusal. Never send the user's prompt through another provider to make resume work. Matching
   provider IDs alone don't prove matching endpoint URLs. Check project overrides and provider precedence without
   sending data to a fallback. Distinguish `modelProviderMismatch`, `modelProviderNotConfigured` and
   `modelProviderPolicyConflict` by structured error data. A bare `-32600` doesn't identify any of them.
6. Respect the existing instruction pointer switch, blocked-agent instruction, user-provided extras and their order
   (R-ANJE2, R-035YF). Keep existing developer and project instructions. Use the documented `thread/inject_items`
   operation once on the new root, as described in [instruction delivery](#instruction-delivery). Never replace
   `baseInstructions`, impersonate a user or synthesize an extra first prompt.
7. Codex owns sign-in and credentials on the destination. Use the normal authenticated installation or configured API
   provider. If needed, `account/read` with `refreshToken: false` distinguishes missing required OpenAI authentication
   from a provider requiring none. Don't require a ChatGPT account for a custom endpoint. Keep identity and token
   details out of the transcript. On expiry, stop sending, preserve the draft and explain where to authenticate and how
   to retry. No Farhelm login, token import, refresh service, OAuth callback, credential forwarding or home sync. A new
   sandbox doesn't inherit a desktop subscription. Recheck the guide's **Auth endpoints** restrictions for the intended
   distribution and deployment before shipping. An existing login doesn't settle permission for a new client, commercial
   product or hosted service.

### Opening the connection

Speak newline-delimited UTF-8 JSON over the child pipes, using the app-server envelope without ACP's `jsonrpc` member.
Send one `initialize` with honest client name, title and Farhelm version. Select `capabilities.experimentalApi` once by
reviewer mode. Keep attestation off. Wait for the matching result, send `initialized`, then issue requests. A connection
is a new process stream, not every viewer attach. Never initialize a still-running process again on supervisor adoption.

Set `capabilities.explicitGatewayOauth: true` in that first message. Omitting it can start a browser without a Farhelm
login button. Follow the
[release's gateway handshake](https://github.com/openai/codex/blob/rust-v0.180.0/codex-rs/app-server/README.md#gateway-oauth-sign-in).
After `initialized`, require a successful `account/gatewayOAuth/read` for the intended provider on every new connection
before authenticated calls, including model discovery. Check the returned provider ID. A successful read establishes
support even if `required` is false. If required, also check readiness (`succeeded`) and errors. Never call the login
RPC. On missing credentials preserve the draft and point to setup on the destination. An unsupported method needs an
upgrade. A timeout or error blocks authenticated work until a successful read. Test a server that silently ignores the
capability. The published default JSON schemas for 0.174.0, 0.177.4, 0.179.0 and 0.180.0 all include the capability and
read method. Verify runtime behavior in step 1, including an ordinary non-gateway account. If a supported release fails
this check, stop there for a compatibility decision. Don't change terminal Codex's minimum version.

Keep client request IDs distinct from the server's request namespace, even when both sides choose 1. Preserve string
versus numeric IDs. Keep a bounded table of outstanding methods, targets and generations. A reply consumes exactly one
entry. Notifications have no id. Process server requests while awaiting replies. Unknown notifications don't change
authority. Unknown requests get an appropriate error. Reject ambiguous envelopes and invalid IDs. Avoid unbounded
logging of stdout, stderr, tool payloads and configuration. Bound each wait for a protocol answer, with separate
treatment for a human decision and a long-running turn. The driver has no clock of its own. Check runtime wakeups for
deadlines even when stdout is silent. A timeout on a mutation is an unknown outcome, never a retry cue.

| Operation        | Request and result                                                                                                                                                                                                                                                                                      |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| New              | `thread/start` with `ephemeral: false`, cwd and launch settings. Validate the returned thread, policy and provider before accepting input. Capture the root from the correlated response. A `thread/started` notification alone can name a child.                                                       |
| Resume by ID     | Accept only a current root from a matching durable Farhelm direct launch on this host. Reject an unknown ID before any Codex lookup. Check metadata and goal, then use `thread/resume` with that ID and `excludeTurns: true`. Reject a different identity, incompatible cwd, child or ephemeral thread. |
| Restart          | Use the captured root in a fresh process, same cwd and kind. Follow the existing confirmation and failed-start rules. Restart with may change launch choices. Plain Restart preserves settled choices. No replay of an initial prompt.                                                                  |
| Reattach         | Serve Farhelm's bounded snapshot, `ReplayComplete`, then live updates. No Codex resume, new prompt, command rerun or fresh timestamp.                                                                                                                                                                   |
| Replace or clone | Follow the existing fresh-launch and confirmation rules. Don't reuse a conversation just because model, host or directory matches. Deleting a Farhelm session never issues `thread/delete` or archives Codex history.                                                                                   |

Use the existing session capture as the proof of origin. A typed ID can only select a captured root that would also
qualify for Restart. Check it on the supervisor, including for CLI, template, agent and Restart with paths. Don't trust
the caller's assertion of origin, Codex's `source` or the mere existence of an ID. No separate registry of past
conversations. A cleared or deleted session doesn't leave an import route. Keep terminal Codex unchanged.

Use `thread.id`, never `sessionId` (shared across a tree), `forkedFromId`, a rollout path, title or `turn.id`. Keep
Farhelm's own session and launch generation separate. Honor the 128-byte opening ID limit. A new thread can exist before
there's a persisted conversation to resume. The release README explicitly says an unused thread may not survive restart.
Neither a live `thread/read` nor `ephemeral: false` establishes persistence. Distinguish an active binding from Restart
eligibility. Refuse missing or ambiguous identities. No silent fresh start. Check for a known live owner before allowing
a second writer, including terminal Codex. The protocol gives no general cross-process lock. Explain the limitation for
an external client editing the same conversation.

Before resume or Restart, use `thread/goal/get` on the captured ID. A cold resume started work without input in the
probe. On an active goal warn that work and spending may resume before the first prompt. Ask on the owning helm,
including on an agent-initiated launch. Bind consent to the host, thread, goal and current launch. Recheck after the
user answers. A changed goal requires a fresh decision. Declining leaves the current session intact. Don't mutate the
goal. Use a metadata-only check before stopping an existing run. If the goal state is unknown, warn and require
confirmation as well. A read followed by resume can't exclude an outside writer.

### Permission choices before the first prompt

Keep the helm's existing policy for who may launch with fewer protections, confirmation banners, remembered choices,
template overrides, clone and Restart with. Propose a separate **reviewer choice within Guarded** rather than treating
manual review as Custom or YOLO. Carry it through persisted launch, preview, approval and settings. Use the same RPC
controls on new, resume and clear.

| Choice                     | `approvalPolicy` | `approvalsReviewer`          | `sandbox`            |
| -------------------------- | ---------------- | ---------------------------- | -------------------- |
| Guarded (default)          | `on-request`     | `auto_review`                | `workspace-write`    |
| Guarded with human review  | `on-request`     | `user`                       | `workspace-write`    |
| Explicitly authorized YOLO | `never`          | No automatic reviewer needed | `danger-full-access` |

Manual review means a human answers the requests Codex raises. It doesn't imply asking for every read or write. Farhelm
must never implement auto-review by approving requests itself. Project trust, sandbox access and reviewer selection are
separate. Check effective `approvalPolicy`, `approvalsReviewer` and the full returned `sandbox` (including writable
roots and network) against allowed settings. Validate `thread/settings/updated` as well. A named profile, external
sandbox or legacy projection which can't establish the intended protection needs a specific decision. No falling back
from automatic review to manual or vice versa without telling the user. On unexpected widening, withhold prompts and
grants, latch the unrestricted warning where applicable and contain active work. An interruption request alone doesn't
establish containment. Reconcile with R-3CZP5 and host approval rules before enabling the path. A managed denial must
never be bypassed.

While automatic review runs keep the item pending. It doesn't need the user's attention. The release schema marks both
`item/autoApprovalReview/started` and `item/autoApprovalReview/completed` unstable. Don't require them or infer a
reviewer from silence. Show an explicit decline separately from command failure and keep it open. Use a supplied,
displayable reason when available. Keep warnings and strict review requirements visible. Offer to steer or, where
verified, Restart with manual review. Don't replay the command or call `thread/approveGuardianDeniedAction`. An
interrupted turn can be the result of repeated denials even without a separate error event. Name the cause only on
explicit evidence such as `tooManyDenials`. Don't label every interruption a user cancellation.

### Models, effort and other controls

Use the helm's Codex catalog for launcher names, family resolution, stale templates, agent CLI and validation. Don't
silently replace it with whatever a remote host reports (R-N4N6K). After the gateway check, page `model/list` for the
selected provider. Check advertised visibility, model wire name, supported reasoning efforts, defaults and input
modalities. Distinguish catalog aliases, model IDs and the value accepted by `turn/start`. Keep the provider default
when the launch selection is blank. A missing list mustn't make a valid default-only provider unusable. Surface a named
choice that the provider rejects or replaces. Never guess capabilities from a model name.

Use `thread/start` or `thread/resume` for the model. There is no top-level effort field there. Test the documented
configuration key `model_reasoning_effort` and check returned `reasoningEffort`. The supported turn overrides are
`model` and `effort`. They set future defaults. Don't send them on a steer. Treat `/model` and `/effort` changes without
a documented immediate settings RPC as explicit **next turn** choices. Follow
[Codex model switches and startup notices](#codex-model-switches-and-startup-notices) for the strip and readback. Retain
the pick through queueing, settle from confirmed thread settings, handle `model/rerouted` separately and don't persist
an optimistic choice as accepted. If a change cannot be confirmed, show that and preserve the last settled state. Check
what happens to a pending selection on rejection, restart, retraction and clear. Reconcile the timing of acceptance with
R-A6JEC. Don't start a dummy turn just to change a setting.

Keep Farhelm's slash menu and its origin labels. Don't advertise terminal slash commands as app-server commands.
`thread/compact/start` is a candidate for an explicit compact action later. Compaction preserves the thread. Skills may
eventually use `skills/list` and typed skill input. Defer skill browsing, shell escape, review mode launch, fork,
rollback, thread management, goals, plugins, MCP setup, account screens and service-tier controls. Surface meaningful
events from configured tools even without controls for managing them. Don't expose arbitrary `command/exec`, `fs/*` or
configuration writes through a remote agent message.

### One turn from the editor to completion

Keep the existing queue at the host. Extend the boolean `SessionMeta.mid_turn_prompts` into a behavior the client can
display and the driver enforces. There are three distinct cases: wait for the turn, split at a prompt (Antigravity
today), or steer in place. R-ATSYP and R-S4ME6 need a Codex exception. Don't change the other two.

1. Accept a launch prompt once after configuration. On ordinary Enter while idle, send `turn/start` with the root ID and
   ordered `input`. Correlate the returned turn and `turn/started` regardless of order. Start one display turn, never
   two. A pending start serializes later submissions until the actual ID is known.
2. While running, Enter immediately sends `turn/steer` with `expectedTurnId` equal to the active turn. The returned
   `turnId` must match. Echo one user message inside the same turn. Keep tools, plan, cancellation target and clock.
   Serialize rapid steers in submission order. No new `turn/started` is expected.
3. Offer an explicit **Queue** action. Keep one host queue with two delivery intents. Keep order within each. Explicitly
   queued work stays queued across steers. A steer is intentionally earlier than that queued work. A submission intended
   for a particular turn must never silently land in its successor. Show whether input is sending, held for the next
   turn, accepted or rejected.
4. Use `clientUserMessageId` to correlate `userMessage.clientId` where supplied. Check its echo on start, steer, history
   and reconnect. It isn't an idempotency guarantee. A stale steer may race completion. On definite rejection keep the
   text and attachments recoverable with an explicit send-as-new-turn choice. On unknown delivery warn and reconcile.
   Don't resend or match on text. Two identical prompts are legitimate.
5. Escape on an empty editor retracts the newest still-queued prompt first. Respect draft, menu, IME, dictation,
   keyboard repeat and Ctrl+C rules. With no queued prompt send one `turn/interrupt` for the exact active pair. If the
   ID is pending, bind cancellation to that start. Cancel outstanding decisions for the target. The interrupt reply
   acknowledges the request. Finish on `turn/completed`, handling completion racing cancellation.
6. Terminate with the actual `completed`, `failed` or `interrupted` status. A final answer, usage update, tool exit or
   `error` with `willRetry` doesn't end the turn. Keep a terminal error visible even when there was partial output. Only
   drain eligible queued input after settling the prior turn and any unresolved blocking state.

Propose a Queue action beside Send with Ctrl+Enter while busy. Keep Shift+Enter for a newline. Hide Queue when idle.
While starting, bind Enter to that pending start. Test these cases at submission and again at dispatch. Only an explicit
answer control ever replies to a child. Ordinary editor input always targets the root.

| Pending request               | Active root                                                          | Idle root                                                  |
| ----------------------------- | -------------------------------------------------------------------- | ---------------------------------------------------------- |
| Root permission               | Hold Enter as a steer for that turn only. Queue holds a later start. | Hold Enter as a new start until permission settles.        |
| Linked child permission only  | Allow root steering and Queue normally.                              | Allow a new root start. Keep the child request actionable. |
| Blocking question from either | Keep the ordinary draft local even when minimized. Disable Queue.    | Keep the draft local. No new start.                        |
| Nonblocking question only     | Normal steering and Queue.                                           | Normal start.                                              |

The maintainer's local-draft rule applies across the pane. A blocking question pauses release of held entries even if a
permission is displayed first. A child permission alone never holds root input. Keep retraction available. When blockers
clear, recheck the original target and return any expired steer for recovery. During cancellation or a known
non-steerable turn keep the draft and offer Queue if no question blocks it. If a held steer expires or Codex reports
`activeTurnNotSteerable`, offer recovery beside the prompt without overwriting a newer draft. Escape retracts the newest
held entry of either kind. A stale retraction never becomes cancellation.

Bind the submission intent at the viewer. Carry the expected run and observed turn through the helm to the supervisor
for cancel as well as send. Give each submission its own Farhelm ID before sending. Separate host receipt from Codex
delivery. Carry bounded dispositions by ID through checkpoints, queue events and snapshots. A retraction key can change
on adoption. It isn't the submission ID. For this adapter replace text matching, inference from a later receipt and
targetless cancellation (R-A70GF, R-HCKBW). Otherwise even a correct `expectedTurnId` can steer the wrong turn if the
supervisor picks the ID when input arrives. Use a local pending-start key before Codex has assigned an ID. Recheck queue
eligibility at dispatch. The schema contemplates `turn/start` adding input to active work. It isn't a documented
compare-and-start operation. Keep explicit queues on the host until confirmed idle. Never send a second copy if an
unexpected turn receives the first. Surface the discrepancy and pause automatic delivery. Show where the prompt landed
and verify settings independently. Label Queue as waiting for the current work to finish. It can't guarantee an
exclusive next turn.

A root turn can start without a submission. Give it its own clock, transcript and controls. Hold launch and queued input
until idle. While active without a reliable turn key, offer neither steering nor a guessed interrupt. Never assign an
unsolicited turn to a pending start by arrival order alone.

For example, a root starts T1, command C starts, the user steers twice, then explicitly queues Q. The first steer is
accepted. T1 completes before the second. Q can start T2 once T1 settles. A late T1 rejection belongs beside the second
steer, never in T2's draft. C can still report its result by its original key. A retry of the same command may ask
twice. Each approval has its own lifetime.

### Files, images and dictation

Keep uploads on the session host with today's chips, paste/drop handling, 32-attachment cap, cancellation, failure,
cleanup and queued byte limits. Build one `input` array from the original text and references. Use text with
`text_elements` as the schema requires. Preserve ordering and boundaries. Ordinary documents have no generic local-file
input variant. Pass their host paths as unambiguous text references, never as shell syntax or a claim that Codex read
them. Name the fallback to the user when the sandbox may not allow reads.

Check `model/list` for the effective model's `inputModalities` (`text`, `image`, `audio`). For supported models use
`localImage` and investigate `localAudio` for the existing WAV. Both take host paths. Confirm actual format, duration,
request size and sandbox behavior before enabling each. A path accepted by an SDK doesn't establish that the selected
model consumes the bytes. Check that an attachment belongs to this session and is the intended completed upload before
asking Codex to read it. Never dereference a path supplied by a reply, child or history as new input. Avoid sending the
same media twice. No new cloud file upload, external transcription or inferred voice text. If native audio is
unavailable, offer the existing explicit path-based workflow with its limitations or keep the recording in the draft.
Never silently discard it or submit the instruction alone.

Reuse the voice origin and duration records. A `localAudio` item isn't proof Farhelm generated a preamble. Fold only
intact generated text, preserve mixed drafts and make recall text-only as the voice plan specifies. Never auto-send into
an approval or question. Check the upload race against draft edits, queued work, focus loss, clear, a different turn and
reconnect. A recording started for one conversation mustn't steer another.

### Rendering the stream

Use a run generation and `(threadId, turnId, itemId)` for live identity. Map to compact stable local keys. Keep an
item's original position and update it in place, including interleaved text. `item/started` establishes the initial
snapshot. Deltas extend that item. `item/completed` is authoritative, not another copy to append. Replace a differing
preview without appending duplicates or moving the reader. A late delta can't reopen a completed item. Completion
without a start can supply a result but no invented start time. Preserve the difference between absent, truncated and
empty content. The current append-only text stream needs an explicit plan for keyed correction and snapshot equivalence
before claiming this works.

| Evidence                                                                                     | Result in Farhelm                                                                                                                                                                                                                                                                                      |
| -------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `userMessage`, `agentMessage`, `item/agentMessage/delta`                                     | Reconcile the user's echo, stream commentary and answer blocks, style Markdown. Phase may be absent. An answer can precede turn completion. Don't turn a hook prompt or tool result into user speech.                                                                                                  |
| `reasoning.summary`, `item/reasoning/summaryPartAdded`, `summaryTextDelta`                   | Group by item and summary index. Show only provider-supplied summaries. Ignore raw reasoning content and text deltas. Show thinking on actual current evidence, working otherwise.                                                                                                                     |
| `turn/plan/updated`, plan items and deltas                                                   | Replace the checklist from structured steps. A plan's streamed prose is separate. Don't count lines in it as steps.                                                                                                                                                                                    |
| `commandExecution`, output deltas and terminal interactions                                  | Show command, cwd, latest output and accessible retained details. Use structured `commandActions` for reads/searches only where unambiguous. Don't reclassify a compound shell command from its spelling. Apply [command folding](#command-folding) using the reported status and optional `exitCode`. |
| `fileChange`, `item/fileChange/patchUpdated`, output and `turn/diff/updated`                 | Render typed add/delete/update/move and the actual patch. Keep apply output separate. Don't fabricate old/new file bodies from a unified diff or display the cumulative turn diff again as an edit. Proposed, applied and failed changes must look different.                                          |
| `mcpToolCall`, `item/mcpToolCall/progress`, dynamic tools, web search, image view/generation | Show bounded supplied names, progress, paths, outcomes and safe details. No automatic link opening, executable UI from tools, fetching remote resources or dumping binary/base64 data.                                                                                                                 |
| Hook, automatic review, sleep, review mode, compaction and limits                            | Report concrete activity and consequential warnings. Don't create a human approval from automatic review. Avoid raw hook payloads, duplicated lifecycle noise and fake progress. Usage, cost and quota displays can wait.                                                                              |
| Unknown item or method                                                                       | Preserve a bounded notice where relevant, keep the transcript usable, and disable any dependent inference. An unrecognized request never implies consent.                                                                                                                                              |

Check display restrictions before projecting a message. Honor `agentMessage.moderation.display` on recovered answers,
including hide and block. Don't leak withheld content through copy, search, accessibility or a stale preview. Verify
which streaming events are safe to render before completion. Never substitute raw response events for a missing message.
Test an asynchronous reply outside the normal foreground sequence.

Keep R-3WY57's supervisor observation clock for comparable live durations. Distinguish Codex seconds on turns from
milliseconds on item timestamps and durations. Don't assign observation time to replay. Preserve known ages through
reattach. Only adopt historical provider timestamps for a matching meaning. A thread's update time isn't a reply's last
text. Don't add parallel durations. Loss of timing evidence hides that duration. Keep the visual phase's contrast,
header priority, path disclosure, copy, selection, scroll anchor, accessibility and non-ticking announcements.

### Requests that need a person

Keep a bounded registry, separate from retained transcript rows. Key by process generation and the server's typed
JSON-RPC request ID. Preserve thread, turn, item, optional callback `approvalId`, exact action, options, arrival time
and displayed revision. The same item can request approval several times, including sandbox retries or subcommands.
Respond to the RPC ID. Never use the item ID as the callback. Check the active request again on the supervisor before
writing. The command's requested action can differ from a parent tool's summary.

Keep the exact request above the draft. Show the origin including a confirmed child, the remaining count and waiting
time. Present each distinct decision without moving the user's selected answer onto a replacement. Retain R-N40W8's 400
ms protection from actual presentation on the current connection, fresh press, full option visibility and draft-safe
keys. Recheck hidden tabs, reconnect overlays, modals, dictation and inactive windows against the open approval feedback
before depending on it. Timers and streaming output never arm an unseen action.

| Server request                                                                 | First supported behavior                                                                                                                                                                                                                                                                                                    |
| ------------------------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `item/commandExecution/requestApproval`                                        | Show the exact command, cwd, environment and reason. Distinguish `writeStdin` from running a command. Offer valid one-time accept, decline and cancel where defined. Never substitute the old command for missing stdin or subcommand details. No persistent rules, session-wide allows or automatic amendments by default. |
| Same request with `networkApprovalContext`                                     | Network access only. Codex groups by host, protocol and port. The default schema gives us host and protocol only. Explain grouping and decline when the port or effective scope can't be established. Don't guess a default port.                                                                                           |
| `item/fileChange/requestApproval`                                              | Use the matching pending `fileChange` item for the full diff. Invalidate on patch change. Decline missing or incomplete changes and non-null `grantRoot`. The latter may grant session-long writes.                                                                                                                         |
| `item/permissions/requestApproval`                                             | Render the actual filesystem and network scope, including restrictions. Return only an explicitly granted subset with turn scope. Empty grant on denial. If exact scope can't be represented, grant nothing and say why.                                                                                                    |
| `item/tool/requestUserInput`                                                   | Experimental. Map local choices (wire options have labels and descriptions, no IDs) to answer strings under each question ID. Respect `isBlocking` and `isOther`. Refuse secret input for now. Never auto-answer, rely on deprecated `autoResolutionMs`, or answer via chat. A connector can ask for consent this way.      |
| `mcpServer/elicitation/request`                                                | Can arrive without a turn ID. For unsupported forms or URLs respond with `action: "decline"` and `content: null`. Don't improvise a browser, secret form or delegated login.                                                                                                                                                |
| Dynamic tool callback, attestation, external token refresh and legacy requests | Don't opt into these facilities. Return the documented negative result or unsupported-method error. Never run a local command or produce credentials for the server.                                                                                                                                                        |

Check each response against the version's allowed decision set. Don't infer additional privileges from a generic accept
label. Managed `humanCommand` requires an experimental capability. Without a capable client the release documentation
says the command is rejected. Show that limitation, never substitute auto-review. The default command request gives no
indication that extra access was omitted. We can't detect the affected subset. For manual review verify the documented
`experimentalApi` opt-in across supported releases, including `additionalPermissions` and `availableDecisions`. This is
a connection-wide change. Check other newly possible requests and notifications, and don't advertise
`requiredHumanApproval` implicitly. Verify a known expanded grant reaches the UI intact. If completeness or the allowed
decisions can't be established, disable command allows and explain the limitation before launch. Never approve an
incomplete fallback request in automatic mode either.

For unsupported questions, including secret fields, return a protocol error and show the consequence. The question
response has no decline variant. Verify how a failed callback affects the turn. Support ordinary questions once the
documented flow checks out, with `answers` keyed by question ID, each containing an array of answer strings under
`answers`. An asynchronous `agentMessage.questions` without a callback is readable content only. It can't create an
approval, an answer RPC or a blocking wait.

Use the [question interaction](#answer-questions-in-the-farhelm-interface) with per-request capabilities. Extend the
shared form beyond ACP's blocking-only case. Verify the experimental callback on the actual reviewer connection before
offering it. Reject duplicate question IDs, ambiguous option labels and unsupported fields before showing a partial
form. Map opaque local handles back to the offered labels. Test free text with no options and an exclusive custom answer
where `isOther` permits it. Don't reuse Antigravity's independent second field for this. Omit generic Decline and Cancel
actions. Putting a form away sends nothing. Show the submitted values in the settled row only with the appropriate
delivery state.

Keep permissions first, then blocking forms in arrival order. Offer a nonblocking question for explicit opening without
stealing focus, entering Waiting or stopping normal prompt delivery. Preserve an existing draft and IME composition
across every transition. A connector may request consent over the same method. Never classify it by question wording.
Where origin is ambiguous treat the choice as consequential, require explicit selection and submission with the full
scope visible, and refuse anything whose effect can't be established. No preselected grant, single-key acceptance or
automatic response. Exercise withdrawal during review and after Submit.

Once an answer is submitted disable duplicate input. Distinguish sent, confirmed and withdrawn. `serverRequest/resolved`
may mean somebody else answered or the server cleared it. It doesn't prove the user's choice ran. Reconcile races with
item completion, turn interruption, replacement and transport loss. Reject stale answers. Keep several prompts in a
stable order and advance only after retiring the displayed one. Time and notify each actionable wait once. A status flag
without a request can indicate waiting but can never manufacture a button. Propose Waiting for an actionable approval or
a blocking question. Keep nonblocking requests available without stopping input. Use existing sound preferences and
transitions (R-E7RV8). Keep automatic review out of Waiting.

### Pinned subagents without child history

**2026-12-28.** A random nickname can hide the task name the parent chose. In direct Codex sessions prefer the supplied
task path. Show `ui/review` for `/root/ui/review` so a second `host/review` stays distinct. Keep terse names as given.
Use the nickname and role when the path is missing, then the numbered fallback. A name can improve after the row
appears. Keep it across reconnects, without changing which child a permission request belongs to.

Keep the compact rows and existing assignment text. Hover shows the supplied name and any assignment even if they don't
fit in the row. The supervisor only keeps a bounded excerpt. Never fetch a child's conversation to fill in missing text.
Stop at naming and passive hover. Check at plan review whether short task names still get in the way.

**2026-12-31.** Claude's subagents now share these rows and get the same hover. Their text can include progress that
changes every few seconds, so an open hover keeps the words it started with. Their names stay as they are. The rows show
no hover while a permission request or form waits.

A delegation call, the child thread and one run of that child have different lifetimes. Record a small current roster
with a stable thread key and a separate run or observed interval. Take the parent link from `Thread.parentThreadId`, not
the tree's shared session ID. Match only explicit edges from a known parent. A fork isn't a child. A send, wait or list
call isn't a new child. Keep unrelated threads off the surface.

The guide lists `collabToolCall` with a single receiver. The release schema uses `collabAgentToolCall` with several and
also defines `subAgentActivity`. Use the published schema for the fields it specifies. Don't infer delivery, order or
completeness from a type. Compare both native runtimes where `multiAgentVersion` is supplied. Pin only confirmed
delegations. For thread metadata require `source.subAgent.thread_spawn` with matching parent IDs. Review, compaction and
memory workers don't belong in the roster. Keep a bare activity event as parent activity until attributable. It supplies
a path usable as a label, no assignment or success verdict. Omit the action if no linked, user-facing progress is
supplied.

| Evidence                                                               | Safe use                                                                                                                                                                                                                                                |
| ---------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `collabAgentToolCall`                                                  | Use sender, receiver IDs, specific tool, prompt where appropriate and per-receiver `agentsStates`. Preserve a delegation record. A multi-target operation does not supply separate assignments. Completion of the call isn't completion of its targets. |
| `subAgentActivity`                                                     | Correlate the explicit agent thread ID and activity kind. A start, interaction, interruption or completion is evidence of that event. Don't count a second report of the same start twice or equate completion with success.                            |
| `thread/started`, `thread/status/changed`, `thread/read` without turns | Confirm a known thread, role, nickname and current state where delivered. Active flags distinguish waiting for approval or user input. Idle is not proof of a successful assignment. `notLoaded` is not proof of death.                                 |
| Root-visible request, state or progress with a reliable child link     | Attribute the action or decision and prioritize it. Never fetch child messages to fill a blank. Treat a status message as displayable only if documented as user-facing progress.                                                                       |

Pin live rows above the composer in stable order. Show the preferred label, known assignment, latest supplied action,
elapsed interval and status where known. Prioritize waiting and failed work, use the mock's three-row target and an
accessible overflow count. Keep targets stable under the pointer. A confirmed child can remain active after a parent
reply. Retire completed intervals to their known delegation or to a compact event at the observation point. A later
follow-up can reactivate the same row. Keep interrupted, failed, unobserved and completed distinct. No child input,
cancellation controls, transcript requests, persisted child conversation history or local summarization. Don't collect
child messages just because a notification includes them.

The schema doesn't promise subscription to every child when starting or resuming the root. Demonstrate actual delivery
for parallel children, nested children, follow-up, a child approval and a parent that replies first. After a gap, mark
affected rows unknown. For previously known IDs try bounded metadata-only reads once per recovery, with explicit
authorization by ancestry. Discard unrelated metadata and previews. No blanket `thread/list`, child resume, repeated
transcript polling or experimental descendant filters. If reliable live state or recovery is missing, show only
substantiated activity and mark coverage incomplete. Don't leave a spinner running forever from an old spawn. Bring the
exact gap back before promising an exhaustive roster.

### Waiting and working at the same time

Carry attention and ongoing work separately through the direct stream, session listings, fresh suspension check and
supervisor consent check. The parent may have replied, one child may need an answer and another may be writing. Display
Waiting and the actionable request. Keep the sandbox awake and apply working-agent Restart confirmation (including
existing explicit confirmation preferences). A waiting-only session retains today's rules. Reconcile R-AM9XZ and R-ZHVGQ
for mixed activity. After a gap use the existing unknown-state safeguards until evidence returns. Don't treat missing
evidence as confirmed activity or a waiting-only state.

A command can also outlive its turn. Keep tracking it by ID after interruption and include confirmed running commands in
those checks. Distinguish a background command from an item whose completion may have been lost. Don't promise Escape
stops it. Individual background terminal management is experimental and outside this proposal. Explain the difference
between interrupting a turn and stopping the session.

### Reconnection, cancellation and replacement

The hardest case is a surviving agent process with a new supervisor. A viewer connection, the supervisor's connection to
its agent host and the child's stdio conversation can fail independently.

| Event                                         | Required outcome                                                                                                                                                                                                                                                            |
| --------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Viewer leaves, reconnects or helm restarts    | Work continues. Rebuild from one bounded snapshot with current items, roster, settings, queue, pending requests and clocks. Re-arm visible decisions. Don't repeat alerts or send input.                                                                                    |
| Supervisor dies between recording and writing | Restore protocol identity, pending operations and the write-ahead bytes. Reconcile host input positions. Replay only bytes the host didn't accept. Verify queued retraction and accepted clear before publishing them.                                                      |
| Supervisor dies after write but before reply  | Continue the same initialized stream. Replay the journal from the checkpoint and match the existing ID. Transport acceptance doesn't prove semantic acceptance. Don't retry a turn, steer, grant or clear on ambiguity.                                                     |
| Missing stdout, malformed or oversized lines  | Invalidate affected actions and times. Withdraw unsafe grants. Reconcile a known root through documented read methods. Reads cannot reconstruct an absent approval callback. If control state stays uncertain, stop sending and surface recovery rather than claiming idle. |
| Agent exits or stdout closes                  | Respect setup failure versus normal exit and the existing five-second broken-stream rule. Surface bounded, redacted diagnostics. Keep the transcript. Never switch automatically to terminal Codex or a fresh thread.                                                       |
| Restart or reopening by ID                    | New app-server, new request namespace. Reapply policy, validate provider, identity and settings. Leave shell tabs alone. An already running thread can resume with unfinished items. Ignore stale completions from the old generation.                                      |

For plain Restart with retained Farhelm history, carry it over the separator and mark unfinished old calls cancelled per
R-TK73X. Don't append the same history from Codex. No vendor history import. When reconciling missing root items, page
`thread/turns/list` for turn IDs and `thread/items/list` for detail. Summary pages omit delegation and tools. Keep page,
byte and time limits. Use only the matching backwards cursor in descending order. Merge by ID, including a repeated
anchor. Keep live decisions actionable during recovery. A resumed unfinished item may be sent as a fresh start with
accumulated text. A running command can complete without its start. Test both. Don't replay old waits, alerts or
automatic actions.

For `/clear`, keep the atomic discard and counts for queued prompts, even when the conversation switch is refused
(R-QHC43, R-BWGME). A ready idle root starts a **new persistent thread** with the same validated options and
`sessionStartSource: "clear"` where supported. Never resend an initial prompt. Hold new submissions during the switch.
Keep old and candidate IDs separate. Publish the new snapshot, replacement binding and fresh queue only after a
recoverable commit. Before commit a definite failure keeps the old identity and reports held input. On ambiguity don't
create another thread or deliver to either until reconciled. After commit ignore late old events and unsubscribe from
the retired thread. Unsubscribe is not cancellation. Never delete or archive the old conversation. Refuse the switch
while known work or unresolved decisions could be stranded. Keep Restart's refusal before viewer detach while clear
holds input (R-BWGME). Don't assume closing a root or interrupting the parent cancels its children.

The capture writer currently keeps the last ID when given no new value (R-K32D7). Give a successful switch a durable
state meaning **current thread, resume unconfirmed**. Withdraw the old offer everywhere, including the store, before
exposing the switch. A reboot mustn't resurrect it. Require documented evidence of persistence before promotion or raise
that missing guarantee when planning. Test immediate Restart, supervisor adoption and reboot between clear and first
input. Keep one-shot named selections separate from the previous capture.

### Storage and migration checklist

- Keep the agent-host contract intact. Check the direct stream, stored launches, checkpoint discriminator, protocol
  hello, viewer snapshots and versioned fixtures together. Use a distinct Codex driver tag. Old ACP checkpoints keep
  their own decoder. Refuse unsupported state without killing the surviving host. Bump the helm protocol for
  incompatible changes (R-Y8JWQ). Choose format numbers from main at execution, after the voice changes.
- Persist only bounded state needed to resume the same conversation. Include outstanding request types and IDs, prompt
  correlation, steers, selected and pending settings, clear state, item keys, request actions and options, child
  relationships and time evidence. Never rely on transcript retention for a permission decision.
- Verify the runtime's per-step outbound bound for pagination, concurrent cancellations and errors. Budget the current 4
  MiB stdout line limit, 16 MiB checkpoint slot, 2 MiB / 8192-event transcript, 4096-event snapshot and 16-prompt / 128
  KiB queue against actual encoded sizes. Exercise escape expansion, big patches, long output and page overflow. Shed
  history before control state. Refuse unsendable input explicitly. Don't lose approval details through a preview cap or
  a dropped update.
- On reconnect bind answer and retract keys to fresh viewer state. Test two simultaneous viewers or replacement
  attachments for duplicate decisions. Treat all remote strings, paths, role labels and Markdown as untrusted. Keep the
  helm's host isolation, link disclosure and redaction rules. No provider payload may initiate local file reads, browser
  sign-in, shell commands, network connections or credential transfer by itself.

### What the Codex probes established

On 2026-12-21 I ran the Linux Codex CLI at 0.174.0, 0.177.4 and 0.179.0 in separate scratch homes. Each app-server spoke
stdio to a test client and used a loopback [Responses](https://developers.openai.com/api/reference/resources/responses/)
provider. The provider returned scripted answers and tool calls. Codex itself handled configuration, prompt assembly,
approval routing, child agents, persistence and cold resume. No account, live model or Farhelm installation was
involved. These are observations to turn into regression cases. R-K9N6P still requires a documented interface and
meaning for every dependency.

To repeat, use an empty home, a scratch project with a repository marker, distinct developer instruction markers in user
and project config and another in AGENTS.md. Start a fresh process for each cold read. Make the provider record only
marker presence, request order and whether authorization was present. For the tests below, use the tool definitions that
the installed Codex sends to the provider. Don't hardcode them in Farhelm. No command needs to be approved.

### Launch probes

- On 0.179.0 `codex --no-daemon --profile NAME app-server --listen stdio://` failed before initialization. The CLI
  explicitly excludes app-server from the commands accepting profiles. All three accepted
  `codex --no-daemon app-server --listen stdio://` with separate `-c` arguments for `projects`, `model_provider` and
  `model_providers.farhelm`. Use the documented
  [configuration keys](https://learn.chatgpt.com/docs/config-file/config-reference) and TOML encoding. Never interpolate
  paths into shell source. The installed app-server help calls this mechanism deprecated. If it stops working, refuse a
  launch that needs these overrides.
- Explicit untrusted overrode a saved trusted project. The provider saw only the base instruction. With trusted
  selected, the request contained the project instruction and AGENTS.md marker, and the project effort was high. A start
  override of `config.model_reasoning_effort` to low came back as low and reached the provider. The user config file
  remained byte-for-byte unchanged. The untrusted warning explicitly exempts skills. This doesn't prove isolation or
  cover every managed setting, hook, worktree or symlink.
- **A provider name collision can send credentials to the wrong endpoint.** On 0.179.0 a project-level provider
  definition was ignored. With a user-level provider of the same name and a dummy `env_key`, overriding the URL and
  omitting the key retained the old key. The local server got an Authorization header. Passing the whole providers table
  also merged the old field. On a clean home the same tokenless launch sent none.
- For a Farhelm endpoint, check for a conflicting provider **before** applying the new URL in a process that could
  already be making requests. Use a separate unmodified configuration read on the destination with the same wrapper and
  trust constraints. Refuse a pre-existing conflicting definition, including inherited auth, headers, auxiliary
  endpoints and unknown settings that affect routing. Keep configuration local and out of traces, checkpoints and viewer
  messages. Verify the effective provider again before opening a thread. This assumes a stable user configuration during
  launch. If the preflight itself can't run safely, leave that endpoint path unavailable. Normal host Codex
  configuration needs no Farhelm provider override.

### Instruction delivery

On 0.179.0 setting `developerInstructions` on a fresh thread replaced the effective developer instruction. On resume it
didn't add the new marker to the next request. Reading `config/read` with cwd and composing the whole string worked for
a new thread, but that would make Farhelm responsible for reconstructing the right instructions on every path.

Instead, after verifying the new thread, call [`thread/inject_items`](https://learn.chatgpt.com/docs/app-server) with
one Responses message, role `developer`, and one `input_text` block containing the Farhelm instructions. Wait for
success before releasing input. All three releases delivered the original marker and the added marker together. The
added marker survived process replacement without reinjection. It didn't create a user message. A fresh child without
inherited history didn't receive it. Don't promise instructions in every child.

Record completion with the root binding, including the disabled case. Repeat for a fresh `/clear` root only. Never
blindly retry an ambiguous injection. Withhold the launch prompt and report uncertainty. A fresh root that hasn't run
can be abandoned explicitly. Treat this as persistent conversation context. Reopening the thread elsewhere can carry it
along. Turning the switch off prevents new injections and cannot erase old instructions. Explain that consequence and
reconcile R-ANJE2 and R-035YF before shipping. Keep secrets out. The protocol doesn't promise that this survives
arbitrary compaction.

### Turn and recovery probes

- Two overlapping `turn/start` calls returned the **same turn ID** on all three versions. A late steer failed with
  `-32600`. On 0.179.0 a valid steer returned the original turn and the user items carried the supplied client IDs. Use
  the queue and stale-target rules above, including for identical prompts.
- `thread/goal/get` returned an active goal before resume in a new process. All three started generating automatically
  after resume, before any user input. Consent and provider checks must precede the RPC. A separate no-goal read
  returned null. Don't treat an error as null.
- On 0.179.0 an unused root disappeared on cold read. A root with just an injected instruction was readable after
  process exit across the sample. Don't inject a dummy message to force storage. For a new root with no accepted work
  keep resume unconfirmed. Before replacing a running process verify a candidate from a separate cold metadata read,
  checking the exact ID and host context. A later failed resume still fails visibly. Never revert to the pre-clear ID.
- On 0.179.0 `localAudio` accepted a one-second silent WAV. The provider received text saying the audio was omitted and
  no audio bytes. The model didn't advertise audio in this configuration. Keep the draft on unknown support, even when
  the RPC would succeed. Positive audio support needs a capable provider.

### Child and approval probes

- With the first multi-agent runtime, two parallel spawns on 0.179.0 supplied distinct receiver IDs, prompts and
  `pendingInit`. One child finished before the parent and one after. Sending a follow-up reused the ID. The send result
  still described the previous completed run before the next child turn started. Don't retire a new interval from that
  snapshot.
- With `multi_agent_v2` enabled on all three, two spawns produced separate `subAgentActivity` items with paths and IDs.
  A follow-up produced `interacted` and another turn on the same ID. Child turn events and parent completion items both
  arrived. Count each interval once. The activity item itself completed well before the child. No separate assignment
  text came with it.
- Child status can arrive before the parent has announced the receiver. Hold bounded provisional state keyed by thread,
  without message bodies. Resolve ancestry using metadata. The v2 spelling is
  `source.subAgent.thread_spawn.parent_thread_id`. Don't depend on a child `thread/started`. In both runtimes the parent
  stream carried child items, so filter before transcript storage. Cold root summary pages omitted collaboration, full
  pages retained it. A metadata read of a known cold child returned `notLoaded`. The experimental descendant filter also
  returned unloaded metadata. It isn't necessary for live pins and doesn't restore a lost live state.
- A child requested approval for a harmless escalated command after the parent replied. The child had
  `waitingOnApproval`, a callback with its own thread and turn IDs and a resolution notification. Cancelling interrupted
  that child turn. The parent had already completed. Never discard a child request on root completion or let it
  authorize a root action.
- For that command all three builds offered one-time accept, a policy amendment and cancel. They didn't offer decline.
  Restrict the UI to the intersection of supplied and supported choices. When approval is unsafe and decline is absent,
  cancel explicitly and explain the interruption. On 0.179.0 even the default connection included `availableDecisions`
  despite its absence in the default schema. Don't depend on that. The tested command requested escalation, not a
  granular extra grant. Keep the documented opt-in and withhold grants whose full scope can't be verified.
- Automatic review produced review events and additional provider requests without a human prompt. The scripted reviewer
  returned no valid affirmative decision. The command was declined. That verifies routing, not reviewer quality,
  successful execution or sandbox enforcement. The Linux host warned about missing namespace support. No shell execution
  or real-account billing claim follows from these probes.

### What to settle before scheduling

Carry these checks into the [first implementation](#codex-implementation-sequence). Run the same example through both
adapters with fixtures. Include an unsupported recording, steering while a command runs, a child waiting on a decision,
a lost viewer, a failed command and a late final answer. Check the actual keyboard bindings, transcript grouping,
truncation and timestamp placement against the landed UI. A capability absent on Antigravity should leave no empty row.
Check the same design against Claude Code's parent tool links and permission callbacks without adding a Claude adapter.

Check signed-out, gateway and normal authenticated hosts. Assert no automatic browser, no credential in traces and no
model discovery or prompt before the gateway check succeeds. Exercise trust and reviewer mismatches on new, resume and
clear. Verify no unauthorized project change, no prompt delivered and no switch to a different account. For manual
review compare a known expanded grant with what the person actually sees. Repeat with missing fields.

For deterministic coverage use a scripted stdio peer behind the real agent host. Split a frame across a supervisor
upgrade, interleave callbacks and deltas, duplicate a completion, inject a newer item type, force replay loss and kill
the peer after it accepts a steer. Delay a viewer cancellation across turn completion, race a queued start with an
automatic goal turn, and test a child approval while a sibling is busy. Assert both what the viewer sees and exactly
what the peer received. Include old checkpoints, large history, two identical prompts, different request ID types, stale
buttons, and a replacement thread whose first event beats its response. Run the same UI scenarios with Antigravity
fixtures and keep terminal Codex launch, status, resume and permissions covered.

Separately, with the usual opt-in, check real local and remote hosts, including Linux and macOS, against the supported
CLI range. Use isolated projects and harmless actions. Verify that an external ID is refused and a captured one resumes,
a Guarded decision, a human decision, a steer racing completion, an interrupted turn, a delegation and a cold resume.
Record version, settings, observed omissions and sanitized event order. Compare rendered panes at wide and narrow
widths, including a pending child request while scrolled back. A passing protocol test won't catch another screen full
of boilerplate.

## Direct Claude design

**2026-12-28, after the [host study](#investigation-for-claude-host-proof).** The maintainer wants to use the Claude
Code installation and configuration already on the session host. Claude chooses how to authenticate. Farhelm neither
chooses credentials nor certifies where Claude sends requests or bills usage. This supersedes the earlier requirement to
prove the destination of every request. Do not repeat the routing study as a prerequisite.

The next deliverable is [a working conversation](#planning-boundary-for-claude). Keep the implementation on the existing
direct-agent path. The following design notes include later capabilities. Only the first delivery described there
belongs in the initial plan.

**2026-12-22.** The maintainer asked for the same depth of preparation as for Codex. This is a proposal for later
planning. It doesn't schedule work or change terminal Claude. The common constraints above still apply. In particular, a
passing experiment doesn't make a private interface usable.

The maintainer wants to use an existing subscription and accepts a separate host-side SDK helper. Keep Farhelm and the
desktop in Rust. The first target is the user's own unmodified installation on a trusted ordinary host. The
[subscription assessment](#why-we-think-this-use-is-defensible) supports doing the engineering without waiting for a
reply from Anthropic. The [account decision](#required-account-risk-decision) covers the first delivery.

The decisive test is what happens if you ask Claude to run a build, send a correction, close the viewer and come back to
a child asking for permission. You'll want to know which prompt Claude picked up, whether the build is still running,
exactly what the child wants and whether Escape will stop the correction too. The SDK has useful answers to all four. A
line of final text and an exit status would lose most of them.

### Why we think this use is defensible

**Assessment as of 2026-12-22.** The distinction we're relying on is who provides the agent and accesses the
subscription. The user installs Claude Code and signs in independently on their own machine or SSH host. Farhelm
provides the editor and transcript, forwards prompts and returns the user's decisions through the official Agent SDK.
Claude Code owns authentication, model requests, the agent loop and tool execution. Farhelm never gets a subscription
credential, proxies inference, sells usage or changes how Anthropic meters it.

Our reading is that the user is running Claude Code through another interface. Anthropic expressly allows users to sign
in to the unmodified binary with a subscription, even on a platform that hosts it. The risk is that Anthropic could
consider a distributed SDK client that forwards prompts to be offering plan access or routing requests on the user's
behalf even when the client never handles credentials. The SDK guidance below doesn't explicitly resolve that case. This
is a working interpretation, with no claim of approval from Anthropic.

Here's what informed that judgment, in addition to Anthropic's published terms.

- In [March, around 04:00 and 11:00](https://rosetta.to/u/t3dotgg/i-need-you-guys-to-trust-me-on-this-sorry-anthropic),
  T3 Code's maintainer explained why he thought driving the local CLI through the official SDK was permissible and how
  little certainty he had. He described his reading of the rules and conversations he'd had.
- In [November, at 14:37](https://www.youtube.com/watch?v=y5TEATUDDfc&t=877s)
  ([transcript](https://www.usetranscribe.io/yt/y5TEATUDDfc/anthropic-ultra)), he reported getting “semi-solid
  permission” from contacts at Anthropic for
  [a change to T3 Code's application identifier](https://github.com/pingdotgg/t3code/pull/28410/changes) related to
  five-hour usage limits. That's evidence of contact over a specific change. We found no public grant covering T3 Code's
  entire integration or other developers. Don't copy that metering change or promise the same consumption rate as
  terminal Claude.
- [T3 Code's adapter](https://github.com/pingdotgg/t3code/blob/b023624e8b92d8322430b783881de76e994a7a6d/apps/server/src/orchestration-v2/Adapters/ClaudeAdapter.ts#L1648)
  uses the SDK. Its [FAQ](https://t3.codes/docs/faq) claims compliance. The March description of sign-in is now stale.
  In December T3 Code [added guided sign-in](https://github.com/pingdotgg/t3code/pull/49783/changes) through the
  [CLI's login command](https://github.com/pingdotgg/t3code/blob/b023624e8b92d8322430b783881de76e994a7a6d/apps/server/src/provider/ClaudeAuth.ts#L249).
  Leave even that outside Farhelm.
- [Zed documents subscription use through Claude Agent](https://zed.dev/docs/ai/use-an-existing-subscription). Both
  products are useful precedents. Neither can grant Farhelm permission. Another developer raised almost the same
  question in [Anthropic SDK issue #512](https://github.com/anthropics/claude-agent-sdk-typescript/issues/512). It was
  open without an Anthropic answer when checked. Revisit it before release. Silence doesn't settle the issue.

### What has to be decided first

**Who pays, and what can Farhelm offer?** Read Anthropic's
[terms for integrations](https://code.claude.com/docs/en/legal-and-compliance),
[Commercial Terms](https://www.anthropic.com/legal/commercial-terms),
[SDK guidance](https://code.claude.com/docs/en/agent-sdk/overview) and
[billing explanation](https://support.claude.com/en/articles/15036540-use-the-claude-agent-sdk-with-your-claude-plan)
together. The last page describes what gets charged when a user runs the SDK. It doesn't grant a third-party product
permission to offer subscription access.

- Anthropic distinguishes an end user signing into its unmodified binary from a third-party developer offering Claude.ai
  login or routing requests through users' plan credentials. Its developer guidance points to Console keys or supported
  cloud providers. Calling the binary with `-p` doesn't settle this. Anthropic describes
  [headless use](https://code.claude.com/docs/en/headless) as an SDK interface too.
- The maintainer accepts the remaining uncertainty with the one-time disclosure below. Stop and reassess if Anthropic
  clarifies the rules against this use. Bundling Claude, preinstalling it in disposable environments, managing login or
  providing an independent harness would each need a fresh assessment. This reasoning covers only the scope above.
- Keep sign-in outside Farhelm (R-RCF9H, R-7GQP7). Claude may use a subscription, an API key or another method the user
  configured. Never have Farhelm select a fallback. Keep terminal Claude available.
- Before distribution, have a human review the commercial conditions, including the competing-product restriction, who
  runs the binary, keeping all its built-in authentication methods intact and who may redistribute what. Don't patch,
  repackage, restrict the binary's login methods or resell usage. Obtain any required commercial agreement before
  shipping. Start with a neutral text label such as **Claude** in Agents with a separate **Farhelm** interface label.
  Clear branding before reusing a mark or calling an SDK feature Claude Code.

**Which supported interface?** Use the
[TypeScript Agent SDK reference](https://code.claude.com/docs/en/agent-sdk/typescript) as the contract below. Unless
linked separately, names of options, methods, callbacks and message fields here refer to that reference. Recheck the
exact package, executable and documented minimum for each operation when planning.

| Route                                                                                                                        | What it buys us                                                                                                                                                 | Where I'd stop                                                                                                                                                                                                                                                                                                                                                                         |
| ---------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Rust launching the [documented CLI](https://code.claude.com/docs/en/cli-reference)                                           | The user's own binary, `-p --verbose --output-format stream-json --include-partial-messages`, streaming JSON input, user replay, `--session-id` and `--resume`. | I found individual control fields documented, no complete third-party transport contract for implementing the SDK in Rust. Don't generate private initialization, permission, interrupt or recovery frames, or depend on undocumented stdio flags.                                                                                                                                     |
| CLI with an MCP permission tool or a [deferred tool hook](https://code.claude.com/docs/en/hooks#defer-a-tool-call-for-later) | Stays in Rust. A possible smaller product if the SDK is ruled out.                                                                                              | Establish the complete request schema, provenance, lifetime, exact decision and cancellation first. An ordinary model tool call must never be able to manufacture a grant. The permission tool can't approve every interactive MCP request. Deferral ends the turn and entails resume. Neither gives us all the Query controls. Denying prompts automatically changes the product too. |
| Official SDK on the session host                                                                                             | `query()` with streaming input, callbacks, task identity, interruption receipts and partial recovery. This is the reference design.                             | Requires a host runtime and a maintained helper. Python also introduces a runtime and needs its own feature audit. Don't assume identical fields or use obsolete preview examples.                                                                                                                                                                                                     |

Use the separate TypeScript helper. Document its narrow boundary alongside R-QDBET in the implementing change. R-5HAG9
keeps JavaScript execution out of the desktop app. The adapter travels as data for the session host. Build one driver.
If Anthropic permits only the CLI route, bring the reduced feature set back for a decision.

If we get an opportunity to ask Anthropic, ask whether this exact SDK design requires approval, whether the answer
differs for CLI-only use, whether we may distribute the SDK helper without the CLI and what SDK/executable version skew
they support. Record the scope of any answer here.

### Required account risk decision

**2026-12-28.** The maintainer approved shipping the experimental integration with the revised notice once tested,
subject to applicable terms. Give the user one global choice in Settings for direct Claude across all hosts. Offer the
same choice on the first interactive launch. Explain how Farhelm uses the official SDK and the host's installed Claude
Code, what Claude handles itself and why subscription terms have been confusing. Ask the user to take responsibility for
any risk under those terms. Usage may incur charges. Leave the ordinary Claude Code choice available in the launcher.
Default to Cancel and keep the draft. Once enabled, starting and restarting need no further account question. Turning it
off prevents new starts and resumes without interrupting running sessions or reattachment. Unattended requests while
disabled fail with directions to Settings. Agents cannot grant this consent. Keep it separate from project trust and
tool permissions. Do not build an account registry or inspect sign-in state.

### Claude owns authentication

Use the installed executable and the same host configuration as terminal Claude. Honor an endpoint the user explicitly
selected in Farhelm through the existing launch path. Otherwise leave Claude’s configured authentication alone. No
sign-in check, credential inspection, settings edits, automatic fallback or provider selection by the helper. Never copy
a desktop login to a remote host or log credentials.

[Noninteractive Claude](https://code.claude.com/docs/en/authentication#authentication-precedence) can use a configured
key without the interactive prompt. Respect the user's configuration. Do not reject it, audit it or add a second
chooser. If Claude reports a sign-in or usage failure, surface it without sensitive details and let the user resolve it
on that host. Keep launch diagnostics and saved state free of secrets.

### What the Claude probes established

On Linux I used the public `query()` API in `@anthropic-ai/claude-agent-sdk` 0.3.354 with an explicit unmodified Claude
Code 2.1.356 executable. Deno ran the scratch script. This doesn't select a production runtime. A disposable home and
config, dummy API key and local scripted Messages endpoint let the real SDK and CLI run without a paid inference
request. The endpoint returned stream events for a tool call and then plain text. It recorded marker presence. No
transcript files, user login or private control traffic were needed.

| Experiment                                                                                                                                                 | Observation                                                                                                                                                                                                                                                    | Consequence                                                                                                                                     |
| ---------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| Open an async input stream, await `initializationResult()`, send a slash-prefixed literal, a second prompt, close and open `resume` with the original UUID | Initialization returned before input. `system/init` repeated. The resumed provider request included both earlier inputs.                                                                                                                                       | Don't use init as a turn boundary. Test both delivery of instructions and preservation of context. An allocated ID alone proves neither.        |
| Use the Claude Code preset with an appended marker and `verbatimPrompts`. Compare `settingSources: []` with a run including `project`.                     | The appended marker and literal prompt reached the provider. The project's CLAUDE.md marker appeared only with project settings enabled.                                                                                                                       | Omitting settings can silently drop repository instructions. Test actual requests, including a changed append on resume.                        |
| Emit a Write, deny it in `canUseTool`, then answer                                                                                                         | Both request and tool IDs were present. The state went through `requires_action` and back to running. The next provider request contained a tool error. The final result was successful with `num_turns: 2`. An assistant block could precede its stream stop. | Preserve the denied tool, show one Farhelm turn and render text once.                                                                           |
| Call `reinitialize()` while Write is pending, submit another prompt before returning the denial                                                            | A background snapshot arrived. I saw only one callback in this run. The next request included the follow-up and one result named two input UUIDs.                                                                                                              | Preserve the live callback. Handle redelivery too. One result can settle several inputs.                                                        |
| Repeat, calling `interrupt()` after sending the second input                                                                                               | The callback signal aborted. The receipt reported one queued input. An error result for the interrupted work was followed by a successful new turn containing the follow-up.                                                                                   | Escape can leave work queued inside Claude. Never resubmit it from Farhelm.                                                                     |
| Emit an Agent call, let the child finish, send a second prompt and resume cold                                                                             | Background membership appeared before task start. Child output carried both attribution fields. A task update, completion and membership change arrived. An extra result without a user UUID list came between the two user results.                           | Counting results closed my first test's input twice. Waiting for results with user IDs fixed the reproduction. Match exact UUIDs in production. |

I also repeated cold resume with a different appended instruction. With the default prompt snapshot, the resumed request
contained the old marker and omitted the new one. With `snapshot: false` on both queries, it contained the new marker
and omitted the old one while retaining the earlier user messages.

Those runs used `permissionMode: "default"`. A second Agent fixture made the background child request Write. The
callback had an agent ID, request ID and tool ID. Denying the child returned a tool error to its next request. In a
separate run with `auto`, human origin and per-message `client_composed`, initialization reported the executable
version, init reported auto, the literal prompt arrived and the same project Write didn't prompt. This doesn't prove the
classifier ran. Verify an actual classified action separately.

These are observations on one pair. The mock didn't establish entitlement, real model behavior, remote process cleanup,
managed policy precedence, reliability of missing fields or parity across releases. Keep the denial, merge, interruption
and child cases as separate fixtures. They disagree in ways a single happy-path recording would hide.

### Process ownership and packaging

Start from [the Codex ownership map](#what-owns-what). Keep existing `claude` selectors, saved launches, PTY hooks,
status detection, positional capture and transcript existence checks terminal-only. Give direct Claude a distinct
durable launch and runtime identity (proposed `claude-direct`). Never convert an existing session by guessing from a
UUID. Audit every exhaustive decision reached from both Claude and Antigravity ACP, including the agent-kind map,
serialized defaults, capability and permission checks at both ends, recipes and CLI help.

- **Helm** resolves the destination, managed checkout, trust, wrapper, model, permissions and launch approval. Apply the
  same checks to New, quick launches, templates, recents, Clone, inherited and agent-requested spawns, Restart with and
  Replace. Show the effective choices to the approving person. Agents can't supply raw SDK options, flags, helper paths,
  credentials or a looser mode. Keep direct launches unavailable to command templates and `farhelm agent prompt`. Shell
  tabs remain PTYs.
- **Supervisor** owns the session, launch generation, persisted identity, direct reducer and checkpoint. Add a sibling
  driver on both creation and restore. Keep provider-specific choices there. Use the same typed direct events for the
  helm and pane. Persist the capability set needed for replay. A new viewer doesn't renegotiate the live query.
- **Agent host** owns one stdio child in the session's lifetime boundary. For the SDK route this is the helper. The
  helper owns one live Query, its input iterator, pending callbacks and Claude subprocess. Keep them alive through
  supervisor replacement. No shared daemon, listener, desktop proxy, new executable per prompt or dependency on a
  desktop installation for a remote session.
- **Helper** translates the official API into a small Farhelm-owned protocol. Keep policy, display, clocks and
  persistence in Rust. Version the protocol independently of the SDK. Start with version, session generation, supported
  operations and limits. Frame bounded records on private stdio. Reserve stdout, segregate stderr and wrapper output.
  Reject incompatible versions before starting a query. No generic method invocation or pass-through JSON. Validate
  fields, sizes, nesting, numbers and IDs at both boundaries. Never truncate an approval into something approvable.
- **Distribution.** Settle how the helper runs in the first PR. Choose one supported runtime for the host. Load the
  pinned SDK from a trusted installation outside the checkout. Use the documented executable option to run the user's
  installed Claude. No runtime downloads, project package lookup or changes to the desktop bundle. Account for signing,
  redistribution and upgrades. Explain any missing prerequisite in the app (R-AXJCJ).

Test a known SDK and CLI pair. Require the minimum version and capabilities the integration actually uses. A patch
update alone shouldn't lock someone out. Explain incompatibilities and leave running sessions undisturbed.

Use the existing agent-host journal, input positions and supervisor checkpoint. Keep host receipt separate from Claude's
acknowledgment of a prompt. Never retry an uncertain action automatically. Preserve a pending decision across an
ordinary reconnect. When output is lost, show the gap and retire stale decisions under R-2G0T3. Avoid a second replay
protocol. Test a partial line at disconnect, late answers, helper death and supervisor replacement. Keep old checkpoints
readable and bump the helm–supervisor protocol for changed wire semantics.

### From launch to the first prompt

1. Resolve the real destination and directory before starting anything that can load project configuration.
   [Noninteractive Claude skips the workspace trust dialog](https://code.claude.com/docs/en/permissions#what-runs-before-you-trust-a-folder).
   Project hooks, helpers or servers can run before the first approval. This includes a supposedly harmless session
   opened to populate a model picker. Never prewarm in an unresolved project. Use destination policy on every path
   (R-ZTZX0). Require affirmative coverage of this directory. Home and its parents are allowed (the maintainer dropped
   their exclusion on 2026-12-31, since a direct session saves no trust). Clarify the scope of the existing switch in
   Settings and at launch. Require it on every direct launch and resume, including requests from other agents. Say that
   project scripts and servers can run immediately. Refuse when uncertain. Don't reproduce the terminal settings edit
   (R-83Q6H) or treat a missing prompt as trust.
2. Pass a deliberate environment to the helper and to Query. Resolve the login shell and wrapper first, then test the
   effective child environment, including wrapper changes. Preserve required session variables, PATH, locale, home,
   config identity and OS services. Exclude ambient launch controls such as automatic interrupted-turn continuation,
   scheduled-run flags and inherited child identity. Preserve managed policy. Keep secrets out of arguments, helper
   frames, the journal, diagnostics and saved launch data.
3. Leave the user's Claude authentication alone as described above. Check the arguments and options Farhelm supplies
   with a test double. No provider traffic inspection or credential matrix.
4. Use the SDK's documented [settings sources](https://code.claude.com/docs/en/agent-sdk/configuration) for trusted
   user, project and local settings. Respect the workspace trust decision before loading them. Do not silently force
   bare mode or replace the user's settings. Report any material SDK differences from terminal Claude.
5. Supply the Claude Code system preset explicitly. Append the existing ordered Farhelm instruction block once (R-ANJE2,
   R-035YF), honoring the pointer switch, blocked-agent instruction and user extras. No checkout edits or synthetic user
   prompt. The
   [prompt snapshot](https://code.claude.com/docs/en/agent-sdk/modifying-system-prompts#change-the-prompt-of-an-existing-session)
   can survive resume. Use `snapshot: false`. Also test removal of the append, compaction and a child. Verify project
   and managed markers survive and stale host instructions don't come back. Don't claim to erase history or that every
   child receives the same prompt.
6. Use [streaming input](https://code.claude.com/docs/en/agent-sdk/streaming-vs-single-mode), one open async iterator
   and explicit `cwd`, `sessionId` for fresh or `resume` for restore, model, effort, permission mode, callbacks and
   partial messages. Resolve initialization and consume events concurrently, with bounded startup and actionable errors.
   Check negotiated features, reported identity, model and effective policy as soon as available. Some fields first
   arrive after input. Don't rely on those to authorize the first send. A late mismatch stops further input, reports
   what might already have run and invalidates unsafe controls.
7. Use the existing model/effort catalog as a starting point. Intersect with the SDK's documented values,
   `supportedModels()` and the destination's constraints. Retain default versus explicit selection, displayed alias
   versus actual model, per-model efforts and unavailable saved choices. Don't substitute a cheaper or more permissive
   model on failure. Start with launch-time choices. Gate live changes on an idle boundary and authoritative feedback,
   including mode downgrade. Never present an unconfirmed requested effort as observed. Test old clients, list/info, CLI
   initial prompts and unsupported options before exposing the launcher.

Set `CLAUDE_CODE_STARTUP_FAILURE_RESULTS=1`. Read `startup_failure_reason` where supported and handle exit without a
result too. Distinguish `provider_not_allowed` and `org_pin_api_key_conflict` from sign-in failure, `bypass_root` from
permission denial, `cli_version_too_old` from missing executable, and `session_held_by_background`,
`worktree_unverified` and `worktree_resume_refused` from missing history. Don't parse stderr to select recovery. Leave
`fallbackModel` unset. Show both models on `model_refusal_fallback` and recheck permissions.

### Initial tool policy

Start with Claude's normal tools and settings. Use documented exclusions only where a tool would break a Farhelm
guarantee. Keep the user's rules in force and decline any approval the pane cannot represent faithfully.

| Group                                                                      | Proposed first profile                                                                                                                                                                                                                                     |
| -------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Reads, search, edits, notebooks, Bash, web search and fetch                | Keep normal permission evaluation. Expose the documented result or a generic tool row.                                                                                                                                                                     |
| Agent, foreground and background tasks, task tracking, top-level questions | Include with lifecycle and decision handling from the first launch. Check remote and worktree isolation arguments separately. If they can start unsupported work before review, exclude the affected tool until constrained through a supported interface. |
| EnterPlanMode and ExitPlanMode                                             | Omit both until entering and exiting can preserve the chosen policy. Showing a task list doesn't require a mode switch.                                                                                                                                    |
| EnterWorktree and ExitWorktree                                             | Omit both. Moving the session would break the directory binding for recovery.                                                                                                                                                                              |
| Cron, scheduled wakeups, remote triggers, workflows and push notifications | Omit. Don't enroll the user in future work, remote execution or new delivery channels. Still handle unsolicited events, including inherited work on resume.                                                                                                |
| MCP, third-party extensions and new tool families                          | Respect the user's configuration. Show unfamiliar tools generically and refuse unsupported grants.                                                                                                                                                         |

### What Enter and Escape do

For the first delivery, Enter sends at idle and queues in Farhelm while Claude works. Keep permission answers separate.
Escape interrupts active work. Do not send a queued prompt on a child completion or an unrelated result. Match the
user's prompt UUID and leave ambiguous delivery visible.

The options below describe possible later work. Mid-turn sending is outside the first delivery.

| Action               | Send                                                                                             | What the user can rely on                                                                                                                                                                                  |
| -------------------- | ------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Send                 | A regular top-level `SDKUserMessage` with a new UUID and `priority: "next"`.                     | May join the current turn after tools, or start another if it ends first. Show pending until there is evidence. A long command can delay pickup.                                                           |
| Queue                | Hold in the supervisor using the shared direct queue.                                            | Remains editable or retractable under the queue's rules until committed to dispatch. SDK `later` gives away that control. Pause on disconnect uncertainty, error, interrupt, replacement or missing media. |
| Send now, if enabled | Human input with UUID and `priority: "now"` on verified versions (CLI 2.1.286+).                 | Can move running work into the background. Other combinations can interrupt it. Don't silently substitute one behavior for the other.                                                                      |
| Escape while active  | Target the observed live generation and activity, then call `interrupt()` once if still current. | Interrupts current work. It doesn't retract sent inputs. Show the receipt's `still_queued` and any still-active children. The SDK method doesn't send `cancel_queued`.                                     |

Use the same Escape order as Codex. Respect active menus, dictation, IME, draft and repeat guards first. On an empty
editor retract the newest still-queued Farhelm input first. Only then does the interrupt row apply. Already sent
messages aren't retractable. Guard against stale Escape twice, in the supervisor and immediately before calling Query. A
completion can still race the SDK call. Don't promise compare-and-swap. Wait for terminal evidence, distinguish a
withdrawn request from a denial and leave the session available. If the receipt capability is missing, report remaining
sent work as uncertain. Never infer child cancellation. Offer explicit Stop for the whole session separately.

An interrupt before the first turn starts can leave listed inputs in the conversation without a response. Mark them
stopped and retained, offer continuation and don't resend. An empty receipt doesn't exclude other work. Ignore unknown
UUIDs and don't expect child inputs in it.

For example, send A, then B during a build, then queue C. Keep A's clock running and mark B sent. If the result names A
and B, settle both against one turn. If it names A alone, keep B pending and give it a new clock when evidenced. Escape
retracts C. A second Escape may interrupt A with B still pending. Explain that B may run next. Without Escape, only
dispatch C once earlier inputs are accounted for, the process is idle, no decision is outstanding and the queue is
eligible. A child completion can still win that race. Give C its own ID and report where it landed. If strict
separate-turn delivery is required, offer manual release where the vendor can't enforce it.

- Record authorship through initial prompts, recall, queue and dispatch. Set `origin: { kind: "human" }` on text the
  person supplied. For application or agent-generated input use `isSynthetic: true`, no human origin and
  `client_composed: true`. Test weaker synthetic UUID attribution separately before supporting agent-supplied starts.
  Ignore observed `command_lifecycle` messages without a documented contract.
- Allocate a stable Farhelm prompt ID before accepting even an initial, voice or repeated identical prompt. Map it
  durably to one vendor UUID per dispatch. Preserve draft, attachments and queue order across lost acknowledgments.
  Differentiate locally accepted, sent to helper, picked up, answered, stopped, failed and unknown. Never infer delivery
  from matching text, an echo, the next assistant block or an input offset.
- Use `user_message_uuids` on stream, assistant and result messages where provided. The singular field names only the
  last merged input. The list has a 64-entry ceiling. Bound outstanding inputs below it and retain unresolved evidence
  across turn boundaries. A submit hook can drop a mid-turn input without any result. After a bounded wait surface
  unconfirmed delivery with Copy and explicit resend warning. Accept later matching evidence. A hook stopping the
  initial prompt may yield success with zero model turns. Show the supplied explanation.
- Track `result_index` per process, including errors and empty results. A gap means loss. Check `origin`, UUIDs,
  `is_error`, subtype, `terminal_reason`, stop reason, number of model calls and pending interrupt together. Success can
  carry an API error. An execution error needn't be a user stop. Keep auth, rate limit, budget, max turns, context,
  provider, tool denial and transport failures distinguishable. Honor reported reset times and retry progress without
  automatic Farhelm retries.
- A `task-notification` can start work without a fresh prompt. This includes more than child completions. Preserve the
  supplied origin and subkind, including peer or scheduled delivery. Don't display synthetic input as something the user
  typed. Suppress empty bookkeeping turns while still accounting for results. Keep real follow-up text, activity and
  duration. Never let an autonomous result clear a pending user message.
- Queue waits for the parent turn. Set
  [`CLAUDE_CODE_BG_TASKS_REPORT_RUNNING=0`](https://code.claude.com/docs/en/env-vars) on supported versions. Check the
  result's `queued_turn_count` too. A positive count blocks dispatch. Zero excludes neither synthetic messages nor task
  notifications. Keep independent background protection even after parent idle.
- Opt into `CLAUDE_CODE_EMIT_SESSION_STATE_EVENTS=1`. Repeated running, requires-action and idle events are independent
  of results and can arrive in either order. Drive Waiting from live decisions, activity from actual work and pending
  sends, completion from outcomes. Use the shared pinned spinner above the editor, freeze finished clocks, keep reply
  ages and local-time hover. Distinguish waiting on Claude, waiting on the user and lost contact. Don't manufacture
  activity from silence or count reconnect time twice.

### What can require a person

[Permission evaluation](https://code.claude.com/docs/en/agent-sdk/permissions) can resolve a call before the
[user input callback](https://code.claude.com/docs/en/agent-sdk/user-input). Rules, hooks, modes and read-only actions
matter. Never advertise approval of every action. Don't populate `allowedTools` as a tool inventory. It grants
permission.

- Target terminal Guarded semantics with explicit `auto` where supported. Separately offer human review via `default`.
  An unavailable classifier, organization restriction or model change can make the requested mode unavailable. Detect
  actual mode and changes, including fallback to default. Refuse a mismatched launch or pause for a new choice. Verify
  `askWhenAutoModeCannotCheck` before enabling it. Surface `autoModeUnchecked` to a human. Never auto-answer it.
- Treat `bypassPermissions` as YOLO with the existing explicit authorization and latch. Don't arm
  `allowDangerouslySkipPermissions` in a guarded session. Even bypass can ask questions or require decisions. Keep
  callbacks installed. Exclude arbitrary live switches, plan-mode transitions and automatic acceptance of edits until
  each transition, child inheritance and restart can preserve authority. A child can have different permissions. Don't
  infer them from its parent.
- Key a request by live generation and `requestId`, keeping `toolUseID` for the transcript and optional `agentID` for
  origin. Hold the promise in the helper. Preserve parallel independent requests, selected question, draft and scroll
  when another arrives. Show destination, directory, origin, exact tool and full relevant input, paths, blocked path,
  server provenance and supplied reason. Keep long text inspectable. Render untrusted values inert, including ANSI,
  bidi, Markdown and deceptive filenames. If scope or provenance is incomplete, unsupported, oversized or cannot safely
  be displayed, decline and explain.
- Offer deny and one-time allow only. Return the original validated input as `updatedInput` for an ordinary allow. No
  edited command, `updatedPermissions`, copied suggestions, remembered allow, directory expansion, settings write or
  mode change. For `defaultToNo` focus decline and disable every single-key allow. Honor `suppressAlwaysAllowRule`.
  Require deliberate confirmation for sensitive actions. Dismissing a view never approves. A deny is local to that call
  unless the person separately interrupts.
- Check the response against the exact request revision. Persist the chosen outcome before sending. Only a matching live
  redelivery can reuse that answer, including the exact input or question answers needed to resolve it. Don't persist
  secrets to make retries possible. If the answer can't be recovered safely, expire and reconcile. Concurrent clicks get
  one decision. Changed payload under the same ID invalidates it. On callback signal abort, withdraw all copies and
  reject late clicks. Do not return null and strand an unresolved call. Distinguish decision sent from tool execution.
  Use result `permission_denials` as authoritative. Live denial events can miss hook denials. Explain
  `auto_mode_unchecked` on the tool, including a missing verdict with success subtype and `is_error: true`.
- `AskUserQuestion` is a form. Validate one to four questions, two to four options each, single and multiple selection,
  free text, previews and skip support. Preserve labels and original questions. Return the documented answers keyed by
  question text together with the required original input. Reject duplicate keys and ambiguous encodings. Don't offer
  generic Allow. Gate skip annotations on `ask_user_question_unanswered_v1`. Agent children can't currently use this
  question tool. Decline an unexpected child form safely. Child tool approvals remain supported. For `ExitPlanMode`,
  tool-specific grants and MCP elicitation, use their separate documented response types or decline explicitly. Never
  open an authentication URL, execute server content or collect credentials via a generic approval. Pending requests
  have to survive a viewer going away.

### Reading the transcript and the pinned roster

Use the landed pane. A Claude-only capability shouldn't add an empty row to any other harness. Exercise the same turn at
narrow and wide widths, while scrolled back, with keyboard navigation, selection, copy, search, reconnect and
accessibility. Preserve a user's fold choices and viewport anchor through corrections.

- Follow [streaming output](https://code.claude.com/docs/en/agent-sdk/streaming-output). Keep provisional text by
  generation, attributed parent, model message and block index. Accept deltas only against their open attempt. Reconcile
  completed assistant blocks even before stream stop, multiple blocks sharing a message ID and replies without partials.
  Use event UUIDs for replay deduplication. Honor `supersedes`, `aborted` and retry invalidation. Replace or mark
  partial output honestly. Don't append result text a second time. Feed stable text through the existing Markdown,
  table, link and quote renderer. Keep reasoning activity separate. No raw thinking, encrypted blocks, signatures or
  invented explanations.
- Join complete `tool_use` and `tool_result` by tool ID and scope. A user envelope can be a tool result. Partial JSON
  never authorizes anything. Separate request, running, output, denied, errored, interrupted and unknown. Render Bash
  command and reported output, file actions and documented edits, search/read groups and generic MCP tools. Fold
  confirmed successes under the shared rule, keep failures open and group repeated delegations without counting them as
  live children. Never infer an exit code, actual diff or tool success from prose. Bound output and mark omissions. No
  fetching paths from model output.
- Show command and elapsed time while running. Main-thread `tool_progress` heartbeats can confirm activity every 30
  seconds. Don't promise live stdout or infer a stalled child from missing heartbeats. Display `api_retry` and
  `subagent_retry` separately. Before offering Send now, handle detached WebFetch and WebSearch with no second result
  and MCP completion via task notification.
- [Task tracking](https://code.claude.com/docs/en/agent-sdk/todo-tracking) is separate from live agents. Only project an
  authoritative plan from documented successful updates. Distinguish replacement lists from incremental edits and clear
  stale projections on loss. Otherwise leave visible tool calls. Compaction is a context boundary, not a new session.
  Show reported progress and context limits when available. Use
  [usage accounting](https://code.claude.com/docs/en/agent-sdk/cost-tracking) at one level, deduplicate repeated message
  usage and never add child or streamed totals to inclusive result totals. Label cost estimates, never present them as
  an invoice or subscription balance. Hide unavailable data.
- For [subagents](https://code.claude.com/docs/en/agent-sdk/subagents) track `local_agent` by process, `task_id` and
  `run_id`. One task can resume. Order run IDs only within that task. Link `tool_use_id` to the delegation only. Match
  messages by `agent_id == task_id`. Resumed children can keep their original parent tool link. Attribute a missing run
  ID by task alone only when unambiguous. Use explicit `parent_task_id` and depth when known, otherwise leave ungrouped.
  Do not guess a parent from recency. A shell, monitor, workflow or MCP task can be active without being a child agent.
- Upsert on `task_started`, apply `task_updated` patches without clearing omitted fields, and use `task_progress` for
  reported description, last tool, counters and time. Settle the matching run on `task_notification`. A late
  notification for an older run cannot close its successor. Use the notification origin's `runId` for a delivered
  follow-up when present. Keep `agentProgressSummaries` off. It requests additional generation. Use supplied
  descriptions and reports only, with fallbacks like a tool name and elapsed time. A task description isn't necessarily
  what it's doing now.
- Read documented Agent `tool_use_result` variants. An async launch isn't completion. For a foreground completion use
  its returned report. In auto on CLI 2.1.271+ a non-fork child can return a handback note with the report delivered
  separately via `SubagentHandback`. Preserve the note and only an explicitly identified parent-facing report. If
  attribution is uncertain, omit the separate report. Leave `forwardSubagentText` off.
- `background_tasks_changed` replaces background membership only. It can precede start. Merge by run, keep foreground
  rows, distinguish a transition from a second child and reconcile removal without inventing success. Keep a bounded
  pinned list with an overflow count and access to all pending decisions. A parent answer doesn't remove active rows.
  Route messages carrying `agent_id` or `parent_tool_use_id` away from the root reply before persistence. No child
  conversations, child prompts, output-file reads or transcript polling. Keep the parent-visible report and approval
  origin. Defer individual stop or resume controls unless the operation can target the intended run safely.
- Carry separate facts for needs-attention and protected work through snapshots, notifications, session list, automatic
  suspension, Restart and Replace confirmation. Show Waiting while a child asks and a sibling works. Protect confirmed
  background work even when the parent is idle. After a gap, reconcile before declaring idle. If still unknown, make
  that visible with a recovery action. Avoid an invisible indefinite billing hold. Don't count ambient watchers as
  active inference by default. Reuse the common policy for intentional long-running work.

### Editor, commands and media

Leave `verbatimPrompts` off so explicit commands remain possible. Require per-message `client_composed: true` except for
a selected, approved native command ID. Preserve paste boundaries via `inline_pastes` where supported. A pasted `/clear`
or `@path` must stay literal. Gate native commands separately using documented noninteractive support and the actual
session command list. No arbitrary execution from autocomplete. Keep local actions distinct from skills. Defer commands
that change auth, settings, model, tools or permissions outside the launch policy.

A real `conversation_reset` replaces the conversation. Handle it even for unknown triggers. Correlate the initiating
UUID when available, fence old events and controls, retire stale title, transcript, plans and draft bindings, and switch
to the reported new conversation ID. Don't confuse that ID with the SDK session locator. Verify cold resume after clear
before exposing it. Use the
[SDK's in-session reset](https://code.claude.com/docs/en/agent-sdk/typescript#sdkconversationresetmessage) for an
intentional `/clear`. Starting a second Claude process would introduce unnecessary questions about credentials and the
lifetime of background work. Test that the original session keeps its launch settings and running jobs. Keep
interruption, clear, compact, Restart and a fresh session distinct.

Use the shared attachment lifecycle and destination transfer limits. For images prove the supported content-block type,
model, media type, dimensions and encoded frame size before submission. Keep text and media in order, send each once,
omit binary data from checkpoints and fail the entire send visibly on transfer or validation error. For ordinary files
use only the supported host path handoff with the destination's access rules. Never send a desktop path to another host.
No new cloud upload.

I found no documented native WAV input for this route. Gate voice separately. A readable path alone doesn't establish
that Claude hears audio. Leave dictation unavailable until the intended path works end to end. No external
transcription, text-only auto-submit or dropping a recording. Preserve unsent drafts and explain the limitation. If
enabled later reuse recording, cancellation, waiting, sent-voice folding and text-only recall without claiming a model
interpretation is a transcript.

### Reattach, cold Restart and stop

| What survived                                    | Action                                                                                                                                                                                                                                                            |
| ------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Viewer or helm went away                         | Restore the supervisor snapshot and deltas. No new query, reinitialization, approval default or prompt replay.                                                                                                                                                    |
| Supervisor restarted, same agent host and helper | Adopt at the checkpoint and replay. Reconcile input positions and command acknowledgments. With a complete journal keep the live callbacks.                                                                                                                       |
| Events missing, Query still alive                | Show the gap, retire stale decisions and leave unconfirmed input uncertain. Never reinitialize the SDK just to fill a journal gap.                                                                                                                                |
| Helper or CLI died                               | Fence old controls, mark unfinished work unknown, retire the live roster, reap the owned process tree and preserve recoverable drafts. Never attach a new helper to private CLI pipes. A new process requires explicit cold recovery.                             |
| Session ended intentionally                      | Fence sends, interrupt active work with bounded grace, call Query `close()` and escalate through existing host teardown and verify descendants on Linux and macOS. SIGTERM can end without a result. Don't paint it as completion. Never kill unrelated sessions. |

End of input can [wait for background work](https://code.claude.com/docs/en/headless#background-tasks-at-exit) and
trigger another turn. Never use EOF as Stop. A broken helper-to-CLI pipe ends the Query. Reserve `reinitialize()` for a
documented recoverable SDK gap with the same Query, if one arises. It can replace hooks and redeliver requests. The SDK
dispatches the wrapper's pending list via callbacks. Wait for the subsequent background snapshot, even empty. No
foreground or text recovery is implied.

Start with [resume](https://code.claude.com/docs/en/agent-sdk/sessions) of Farhelm-created direct sessions only. Store a
typed locator bound to destination, canonical working directory, config identity and launch generation. Separate
allocated, observed, eligible and known-degraded states. A session with no prompt might have nothing to resume. On
`session_writes_lost` show the risk and disable assertions of continuity. Never scrape a transcript, choose the latest
session, offer arbitrary `--conversation`, fork implicitly or reconstruct a conversation by replaying prompts.

Check `getSessionInfo(id, { dir })` with the same configuration and directory before cold resume. Never omit `dir`,
which allows a wider lookup. Check the bound directory separately. Metadata can't prove complete history or exclude
autonomous work. Initialization doesn't supply a guaranteed session ID. Require a verified directory, explicit resume
target and matching first session-bearing event. If verification requires input, hold automatic sends and make that
limitation explicit before any manual continuation.

For Restart, verify launch prerequisites before tearing down the old session. Explain in Restart help and existing
confirmations that goals, scheduled work or interrupted activity may continue and incur charges. Use the usual Restart
rules without another confirmation after enablement. Don't set `CLAUDE_CODE_RESUME_INTERRUPTED_TURN` implicitly.
Interrupt active work first with bounded grace. Ensure only one Farhelm writer, including simultaneous clone and
recovery requests. Warn against external concurrent resume. Bind replacement to the same ID and verify it before
releasing pending input. Handle early events and `unfinished_at_resume` for the correct prior run. Don't carry forward a
live approval, timer, callback or assumed active child.

If missing, expired, unsupported, on a different host or unexpectedly fresh, keep the old history with a clear failure
and an explicit start-new choice. Don't silently change directory, identity, provider, mode or model. Distinguish a
failure before replacement from one after the old process ended. Delete only Farhelm-owned state under the existing
lifecycle. Don't remove vendor history or add startup sweeps.

### Planning boundary for Claude

**First delivery.** Make it possible to choose Claude in the Farhelm interface on a trusted ordinary host, send a
prompt, follow a tool call, answer a question, interrupt and come back to the same conversation. Keep terminal Claude
unchanged. Use one implementation plan with small reviewable PRs. A helper demo or test fixture alone is incomplete.

1. Connect the official TypeScript SDK helper to the existing agent host and a sibling supervisor driver. Settle
   packaging here. Pass the installed executable explicitly. Exercise two turns through production code with the
   existing test provider. Keep the choice hidden until a user can finish a conversation.
2. Carry prompts, streamed replies, tools, permission requests, questions and completion through the common pane. Keep
   repeated prompts distinct. Show which child needs a decision. Never answer twice or apply a stale answer. Preserve
   Stop, interrupt, status and the existing queue semantics where supported. Show only supported controls.
3. Reconnect to the same live helper through viewer and supervisor replacement. Keep gaps visible and retire stale
   decisions after lost output. Cold Restart resumes the named conversation through Claude, without resending prompts or
   replaying approvals. Surface an unavailable resume honestly. Keep old terminal sessions and their saved launches
   working.
4. Wire the host prerequisite, selector and account decision into launch and resume. Verify the complete interaction in
   the app with a scripted agent on Linux and macOS, including remote use, failed launch and recovery. Check Codex and
   Antigravity still work. The maintainer authorized isolated tests using fixed downloads, a local simulated provider
   and dummy data. Real account tests and paid prompts require separate permission.

**First-use setup.** On the first launch attempt, show everything the user needs to install missing prerequisites on the
named session host. Give the exact installer link, steps and copyable commands for that platform, and a way to retry
without losing the draft. A user should be able to finish without looking up documentation.

**Later milestone — simplify Claude setup.** Remove the need to install Node.js and the SDK by hand on each host.
Revisit distribution, licensing, compatible updates and the experience on remote hosts after the first delivery. Keep
already running sessions working. This is independent of shared history.

**Done — Claude (Farhelm) on macOS session hosts.** Checked 2027-01-01 on a disposable Apple silicon Mac (macOS 26.6.2,
Claude Code 2.1.358, Agent SDK 0.3.358, Node.js from nvm) with a local stand-in for the model. The desktop app launched
a session, ran a Write, then stopped and restarted it. The driver test passed both in the logged-in session and from a
launchd Background job, which is how a remote Mac's supervisor runs. No SSH host was added through the app and no real
account was used. A Background job can't read the login keychain, so a sign-in made at a remote Mac's screen doesn't
reach Farhelm. The pane now says to sign in from a terminal tab. Homebrew's `claude-code` cask was 2.1.352 that day,
below the minimum. Intel Macs and Linux arm64 stay unsupported.

**Later milestone — track active main turn during subagent permission waits (Codex and Claude).** Currently, in both
Codex (Farhelm) and Claude (Farhelm), when only a subagent awaits permission approval and no other subagent or outliving
command is running, the session reads Waiting without confirmed background work, so Stop, Restart, Restart with…, and
`farhelm agent restart` proceed without asking even while the main conversation is still working. This gap is
temporarily accepted for both agents (`R-ZHVGQ`, `R-N0Z5E`, `R-SCEC9`); revisit and address it for both Codex (Farhelm)
and Claude (Farhelm) together.

**Later milestone — send now in Claude (Farhelm).** Asked for 2027-01-01. A message sent while Claude works waits for
the turn to end. Add a way to punch through that, like `Ctrl+X Ctrl+S` or `Ctrl+Enter` in Claude Code. There it
[sends everything queued right away](https://code.claude.com/docs/en/interactive-mode#when-claude-code-sends-what-you-queued).
Running commands and subagents move to the background and Claude reads the messages in the same turn. If Claude is only
writing, or what runs can't move, it interrupts the turn and the messages go next. The SDK side is the "Send now" row
under [What Enter and Escape do](#what-enter-and-escape-do). To settle when planning:

- Which key, and what to click. `Ctrl+Enter` already means the opposite in Codex (Farhelm), where it queues.
- Whether it sends everything waiting, as Claude Code does, or can also send a single message.
- Whether an ordinary message should also stop waiting for the whole turn. Claude Code hands it over once the running
  tool calls finish.

**Later milestone — change the model and effort while Claude (Farhelm) runs.** Asked for 2027-01-01. In Codex (Farhelm)
you can switch with `/model`, `/effort` or the strip above the prompt. Claude only takes them at launch, and everything
else points to Restart with…. Make them work the same way in a running Claude session. The SDK has
[`setModel()` and `applyFlagSettings()`](https://code.claude.com/docs/en/agent-sdk/typescript#query-object) for it, the
second with an `effortLevel`. To settle when planning:

- What a switch during a turn does to the reply being written. Between turns, an `effortLevel` set this way applied from
  the next request in a test against a stand-in for the model (Claude Code 2.1.354).
- When the strip may call a switch done. It only shows what Claude reports, never what was asked for, and the two can
  differ. An environment variable, a cap in the settings, the model or a skill can each overrule the effort.
- What to offer in a Guarded session. It needs Claude's auto mode, which not every model supports.
- How the choice survives Restart, `/clear` and a supervisor replacement, without changing the user's own Claude
  settings.
- What happens to the effort when the new model doesn't support it, or when Claude falls back to another model.
- Sessions that were already running keep their old helper. They need an honest answer too.

**After the first delivery.** Start shared conversation history once direct Claude works. Leave optional media, usage
reports, additional commands and richer child presentation for separate work. No prerequisite to prove how every user's
Claude configuration behaves.

## Interface audit findings

**The original folding decision is superseded by [command folding](#command-folding).** A successful tool call can leave
the command's exit status unknown. Sending another prompt while Antigravity is working steers the same turn according to
Google. Farhelm ends one turn and starts another. Don't use that boundary to measure how long the agent worked.

This audit covers local `agy acp` in Guarded and YOLO over ACP v1, targeting Antigravity CLI 1.6.1 and checking the
assumptions behind the 1.5.28 adapter observation and the 1.5.30 notes in TODO.md.
[Google's ACP guide](https://antigravity.google/docs/ide/extensions/acp/) covers third-party clients. It's a rolling
reference. The [release history](https://antigravity.google/docs/changelog/) snapshots available during review differed
on whether they included 1.6.1. The findings describe the published interface. Coverage of individual builds across
Farhelm's two-week support window remains unverified (R-J5SR4). Trials can't establish support (R-K9N6P).

The implementation references below are to the supervisor's `direct_agent/antigravity.rs` and `direct_agent/acp.rs`
unless otherwise stated. The rules describe what Farhelm intends. The findings leave them and the running adapter
unchanged.

### What the transcript can show

[ACP v1 tool calls](https://agentclientprotocol.com/protocol/v1/tool-calls) identify a call by `toolCallId`. A
`tool_call_update` can change individual fields. Supplied `content` replaces the array. Google describes commands, paths
and streamed edits. Neither reference promises a complete command line or a live stdout stream for every call.

- `start_tool` reads the title, `locations` (path and line) and bounded text and diff content (path, old and new text).
  `tool_kind` recognizes read, edit, delete, move, search, execute, think and fetch. Anything else becomes Other.
  `update_tool` drops updates for forgotten calls, ignores kind changes and sends only the outcome and optional body
  with a finishing update. A missing detail can also mean Farhelm dropped it.
- `completed` and `failed` report tool success and failure. Other statuses leave a new call open. `execute` includes
  running code. Neither Google nor ACP v1 says a completed execution implies exit zero or specifies a reliable exit
  field here. `rawOutput` is arbitrary JSON and the driver doesn't read it.
  [ACP client terminals](https://agentclientprotocol.com/protocol/v1/terminals) have a nullable `exitCode`, but Farhelm
  disables that capability. This is why `antigravity-acp-turn-transcript` kept completed commands expanded by default
  (R-F20D9). Never infer success from the title or output.
- [Content blocks](https://agentclientprotocol.com/protocol/v1/content) support text and resource links. A file URI
  doesn't establish access. Farhelm shows assistant and thought text as it arrives, and treats each replayed user text
  chunk as a prompt during load. It ignores message IDs. A chunk needn't be a whole message. Replay arrival gives no
  original timestamp.
- Farhelm replaces its bounded [plan](https://agentclientprotocol.com/protocol/v1/agent-plan) checklist on update, keeps
  content and status, ignores priority and treats unknown states as pending. It takes names and descriptions from
  [command updates](https://agentclientprotocol.com/protocol/v1/slash-commands) and sends agent commands as ordinary
  prompts. Its own `/clear` is separate. It ignores usage updates, limits notices for unknown updates and stray output
  and refuses unknown requests (R-GB1W8). Silence gives no evidence of idle time.

### Steering and cancellation

**Turn boundary contradicted.** Google's [Work with the agent](https://antigravity.google/docs/ide/extensions/acp/)
describes same-turn steering. [ACP v1 turns](https://agentclientprotocol.com/protocol/v1/prompt-turn) describe another
prompt after the response. Neither explains which overlapping reply ends the work, in what order replies arrive, or
whether background commands survive steering.
[ACP v2's preview](https://agentclientprotocol.com/protocol/v2/prompt-lifecycle) separates prompt insertion from
foreground state. Farhelm speaks v1.

`takes_prompt_mid_turn` always returns true. Once ready, Farhelm sends immediately unless it knows of a pending
permission request or has sent a cancel on the turn. It synthesizes `end_turn`, ignores the earlier prompt's eventual
reply and carries running calls into a new turn (R-ATSYP, R-7SXR6, R-S4ME6). That can hide a stop or error. Even for a
single prompt, Farhelm assumes normal completion if the required `stopReason` is missing or unknown. Only `end_turn`
explicitly reports that. It recognizes token and request limits, refusal and cancellation separately.

ACP uses `session/cancel`, cancelled answers to outstanding permission requests and a cancelled prompt response. Updates
can still arrive in between. Google says cancellation ends open calls and abandons permission requests. Farhelm also
marks unfinished calls Cancelled locally at ordinary turn end and when clearing replayed calls after load. Neither a
local label nor a closed tool call establishes that every background process exited.

### Launch and permissions

**Documented launch.** The helm's `launches.rs` uses Google's `agy acp` over standard input and output. YOLO adds
`--dangerously-skip-permissions` for automatic tool approval. Google's
[CLI permission rules](https://antigravity.google/docs/permissions/) give explicit deny and ask rules priority even over
that preset. Google limits its recommendation to sandboxed or disposable environments. The supervisor skips the initial
mode switch for YOLO. Offering just Guarded and YOLO, defaulting to Guarded without a flag and borrowing the terminal
agent's model catalog are Farhelm choices in `farhelm-proto/src/launch.rs` (R-GXK7M, R-X38P6).

**Documented Guarded IDs.** Farhelm prefers `auto`, which can approve edits and safe commands and asks before
irreversible actions. Availability depends on account and OS sandbox support. The fallback `default` asks about edits
and commands subject to [permission settings](https://antigravity.google/docs/permissions/). Guarded doesn't promise a
question for every action.

**Optional mode reports.** The deprecated [session modes](https://agentclientprotocol.com/protocol/v1/session-modes)
interface supports `session/set_mode` and `current_mode_update`. The
[v1 schema](https://agentclientprotocol.com/protocol/v1/schema) allows missing or null `modes` on new, resume and load.
Google doesn't promise them on every opening. Unless already in a mode Farhelm accepts, a failed or unavailable switch
fails Guarded setup before a prompt, including on Restart and after a successful conversation switch with `/clear`
(R-3CZP5).

Google also exposes the `mode` config option.
[ACP recommends](https://agentclientprotocol.com/protocol/v1/session-config-options) clients supporting config options
use those exclusively. Agents should keep both interfaces in sync, but needn't. Farhelm treats the mode option and the
`switch_mode` tool as Other. Guarded and the observed YOLO flag can miss a change reported only through configuration.

**Unverified bypass detection.** Farhelm accepts IDs ignoring ASCII case, even an unlisted current ID, but excludes
listed modes whose ID or name contains `yolo`, `bypass`, `skip` or `dangerous` ignoring case. Google documents neither
matching rule nor a full bypass among its four listed modes. A label can wrongly prevent launch or misstate whether a
switch enabled YOLO. Opening alone never sets the observed YOLO flag. A switch classified as unrestricted sets it even
if its answer was lost. It survives switching back and clearing, but a supervisor restart can clear it without a listed
unrestricted current mode.

**Questions and approvals.** Only a pending `session/request_permission` puts the session in Waiting at the supervisor
(R-CGZ9J). Google describes [elicitation](https://agentclientprotocol.com/protocol/v1/elicitation) forms for questions.
Farhelm doesn't advertise that capability, so the agent asks in chat without triggering Waiting.

The [tool permission protocol](https://agentclientprotocol.com/protocol/v1/tool-calls) supplies a session ID, a tool
update and choices. Farhelm answers with the selected option ID or cancellation. The option name gives the scope. The
allow/reject and once/always kinds are presentation hints. Farhelm maps unknown kinds to AllowOnce. For a restored
request missing its action, it trusts rejection kinds as safe refusals and won't send an approval. Farhelm fixes the
displayed action and choices at arrival, filling omitted fields from the running call. It cancels unshowable, oversized,
wrong-session or replay requests and withdraws uncertain requests after output loss. Its reconnect and stale-answer
safeguards are local (R-N40W8, R-2G0T3).

### Opening and continuing conversations

**Unchecked negotiation.** [Initialization](https://agentclientprotocol.com/protocol/v1/initialization) requires
compatible versions. Farhelm identifies itself as `farhelm`, requests version 1, disables client file and terminal
operations, but doesn't check the returned version. Google documents reuse of CLI credentials. A client needing
interactive sign-in can fail here.

**Documented continuation.** [Session setup](https://agentclientprotocol.com/protocol/v1/session-setup) covers an
absolute working directory, an empty MCP server list and independent sessions on one connection. The initial prompt
follows setup over ACP. For a named start or Restart, Farhelm prefers `session/resume` without history
(`agentCapabilities.sessionCapabilities.resume`, an object). It accepts any non-null advertisement, even malformed
`false`. When unavailable or refused it tries `session/load` if `agentCapabilities.loadSession` is true. Load replays
updates before success. Failure to continue leaves the carried transcript, sends no initial prompt and never substitutes
a fresh chat (R-JE2Q9, R-A6JEC). Google supports CLI conversations and imports conversations from earlier ACP extension
releases under the same ID. Reopening App and IDE conversations fails with `-32002`.

**Local ID restrictions.** The v1 schema requires a unique string `sessionId` on new. Neither reopen response defines a
replacement ID. Farhelm keeps the requested ID by default but accepts a returned one, which could redirect later prompts
and capture. Neither reference guarantees Farhelm's ID restrictions.

- Opening needs a nonempty ID without controls, at most 128 bytes (`MAX_SENT_CONVERSATION_ID`). An overlong requested ID
  fails before sending it.
- Named starts and capture also require graphic ASCII without quotes or backslash, no leading dash, no reserved
  placeholder and no `pi:`, `omp:`, `codex:`, `grok:` or `claude:` prefix (supervisor `agent_kind/mod.rs`,
  `accepts_reported_conversation`, and `farhelm-proto/src/conversation.rs`). Farhelm reports an ID for capture only with
  a continuation capability. A usable live ID can thus fail capture for Restart.
- Farhelm's `/clear` discards held prompts on a ready run and asks for `session/new` only when idle and otherwise clear
  to switch. It requires a different, capture-compatible ID even without continuation. An invalid ID leaves the old
  conversation but doesn't restore discarded prompts. It never repeats the initial prompt (R-QHC43, R-BWGME).

### Settings and instructions

**Documented IDs, unreliable categories.** Google documents `model` and `thought_level` as option IDs. The account
determines the models and the model determines the available thinking levels. There's no guarantee the terminal catalog
matches. Farhelm identifies them by optional `category`, which
[v1 configuration options](https://agentclientprotocol.com/protocol/v1/session-config-options) reserve for presentation.
ACP explicitly forbids requiring categories for correctness. Farhelm relies on them to apply launch choices, so a
missing category can prevent setting the requested model or effort. Farhelm flattens groups recursively and ignores
option type. The documented select shapes are flat or grouped one level deep.

**Unconfirmed settings.** Farhelm matches launch choices by value ID then label ignoring ASCII case, and carried choices
by exact ID. It applies model before effort because the options can change. `session/set_config_option` takes a session
ID, config ID and offered value and returns the complete configuration. A `config_option_update` can replace it too.
Neither document promises request-order replies. Farhelm assumes that order. A select requires `currentValue`. Farhelm
can infer the first choice when omitted, fill in a requested value still offered on success or trust a bare
acknowledgment. That can show or save a wrong model or effort across Restart and `/clear`. ACP also defines ordered
initial `configOptions` on new, load and resume when `sessionCapabilities.options` is advertised. Google support for
that capability is unverified.

**Unverified instruction delivery.** Unless instructions are off, Farhelm sends `_meta.antigravity.systemPrompt.append`
on new (including clear), load and resume without negotiation (R-C30Z4).
[ACP extensibility](https://agentclientprotocol.com/protocol/v1/extensibility) allows custom metadata. That page gives
no blanket requirement to ignore unknown keys and Google's guide doesn't document this key. A successful opening doesn't
establish delivery. The standard session setup above defines a different, top-level `systemPrompt` with text blocks and
mode `append` when advertised through `sessionCapabilities.systemPrompt`. Google support is unverified. On reopen the
agent may retain earlier instructions when omitted or defer a change.

### Decisions for review

These are the audit's recommendations for the maintainer to consider before changing behavior.

- How should Guarded handle unknown modes? Read and set the documented `mode` option by exact ID and stop sending
  prompts when approval behavior is unknown, even if that limits mode switching.
- Resolved by the [question design](#answer-questions-in-the-farhelm-interface). Extend Waiting to blocking forms when
  implemented. Keep permission decisions separate.
- Should prompts queue until the reply? Give up immediate steering until there's a documented way to track overlapping
  replies within one turn. Defer timing that depends on this boundary.
- When should opening fail? Reject incompatible negotiation and conflicting reopen IDs to avoid misdirecting prompts.
  Allow a usable new session with a visible warning if Restart can't recover it.
- Which settings should carry over? Use Google's IDs and leave incomplete answers unconfirmed even if that loses a
  selection.
- When can Farhelm send instructions? Require advertised standard append and otherwise omit them, with no hooks, trust
  setup or checkout changes.

### What transfers

Keep unknown outcomes visible and let each integration say what it can report (R-48XTJ).
[Codex app-server](https://learn.chatgpt.com/docs/app-server) steers the active turn with `turn/steer` and a matching
`expectedTurnId` and documents an optional `commandExecution.exitCode`. The
[Claude Agent SDK](https://code.claude.com/docs/en/agent-sdk/typescript) can combine queued inputs into one turn after
an interrupt and report elapsed seconds in `tool_progress` independently of assistant text. Progress alone says nothing
about exit status. Each provider needs its own evidence for permissions, identity, replay, settings, instructions, turn
boundaries and command results.

## Subagent event contract findings

The supported minimum is the delegation tool call when reported (R-F20D9), alongside the session's own turn and
permission state. A child can outlive the call and the parent's first reply. An open turn doesn't identify which
children are still busy. Hold off on pinned rows.

This review checked the rolling guides on 2026-12-20 against Antigravity CLI 1.6.1 (the trial version and latest entry
checked in the [CLI changelog](https://github.com/google-antigravity/antigravity-cli/blob/main/CHANGELOG.md)). The trial
establishes no contract (R-K9N6P). Google's [ACP guide](https://antigravity.google/docs/ide/extensions/acp/) documents
`agy acp` over ACP v1. Farhelm's Guarded prefers `auto` when available and falls back to `default`
(`direct_agent/antigravity.rs`). Auto allows edits and safe commands and asks about irreversible actions. CLI rules can
also allow or deny without asking. YOLO (`--dangerously-skip-permissions`) auto-approves tool permission requests unless
explicit CLI deny or ask rules apply (see "Launch and permissions" above). Neither mode promises a separate child event
stream or reliable hook delivery.

### What Google documents about background work

The [CLI release notes](https://github.com/google-antigravity/antigravity-cli/blob/main/CHANGELOG.md) describe behavior
relevant to the editor without specifying a child identity on the wire.

- 1.5.15 keeps the prompt turn open across wake-ups for non-daemon background work and subagents. Daemons needn't hold
  it open. This explains why the session can still show Running after a reply. Don't infer a child outcome from a turn
  boundary, particularly when another prompt interrupts it (R-7SXR6).
- 1.5.10 describes forwarding activity and permission requests after a turn and stopping background work and subagents
  on prompt cancellation or session close. Neither operation supplies a per-child receipt.
- 1.5.16 describes forwarding child approvals, forms and questions to the editor and routing answers back in `default`
  and `accept-edits`. Don't extrapolate to `auto` or YOLO. The note doesn't say which session ID arrives. A request
  relayed on the root alone can't identify the child. 1.6.0 mentions a 60-second permission timeout specifically for
  `self` and hidden `run_workflow` workers. Don't use that as a general ACP deadline.

### What a client can learn over ACP

[Initialization](https://agentclientprotocol.com/protocol/v1/initialization) selects a major version.
[Subagents](https://agentclientprotocol.com/protocol/v1/subagents) are optional even within v1. Farhelm's
`direct_agent/acp.rs` omits `clientCapabilities.subagents`, so the server must withhold child announcements. In the
separate trial the client sent `subagents: {}`. That lets the server expose children. It need never do so. There's no
corresponding server flag. The first `subagent_update` is the evidence, and even then some work can stay on the parent.
Google's [ACP server guide](https://antigravity.google/docs/cli/acp/) makes no commitment to expose children in either
mode.

For a server that exposes children, the protocol distinguishes ownership, assignments and activity.

- An announcement's `params.sessionId` names the immediate parent. Its `update.sessionId` identifies a child
  conversation that can take more work. This distinguishes siblings and preserves nesting. Tool updates can interleave
  across sessions. A call ID is local to its session. A tool's optional `session` reference can link the operation to a
  child, including a wait on an existing child. A role (`description`) or reference alone doesn't identify an
  assignment. A `session_message` can name the parent as `senderSessionId` and link both views via `senderMessageId` and
  `recipientMessageId`. Use only an explicit assignment link. Otherwise use a neutral label. Never match by timing,
  order or spawn text.
- The parent's update reports the child's foreground state when known. `running` can outlast a parent reply.
  `requires_action` says someone needs to act. `idle` allows reuse and needn't give a reason. `unknown` reports lost
  visibility. Attribute permission requests by their own session ID, including a parent's request to delegate. Keep the
  original request with its source even across reuse. A state change grants no authority to answer or cancel.
- On disconnect, drop any claim of current activity. Reconnect through the parent and discard old child state and
  capabilities. With `session/load`, only updates after the successful response can confirm current state. With
  `session/resume`, updates can be current even before the response, but discard them on failure. Restoration is
  provider-dependent. Missing evidence leaves the outcome unknown.

Advertising support would commit the client to handling child requests, session messages and method restrictions even
outside a parent turn. No child history is needed for this investigation.

### What the hooks add

The ACP guide lists only workspace `.agents/hooks.json` and global `~/.gemini/config/hooks.json`. The
[native hook reference](https://antigravity.google/docs/hooks/) explicitly includes custom ACP clients in the CLI's
discovery and execution model, including installed plugins. The
[CLI plugin guide](https://antigravity.google/docs/plugins/) lists `~/.gemini/config/plugins/`. The
[discovery guide](https://antigravity.google/docs/customization-discovery/) also lists workspace `.agents/plugins/`. The
ACP flag list gives no per-launch hook file. CLI settings aren't a hook location.

- A delivered event identifies a conversation by UUID. From CLI 1.5.22, `rootConversationId` equals `conversationId` at
  the root and identifies the top ancestor otherwise. Given a known root, distinct IDs can distinguish concurrent child
  conversations even without an assignment. They don't tell us the immediate parent of a nested child, whether the child
  is on its first assignment or which ACP session ID corresponds to the UUID.
- Native `SessionStart` describes a new conversation without promising every child start or identifying reuse.
  `PreToolUse` and `PostToolUse` can identify the reporting conversation's tool and arguments. One `invoke_subagent` can
  take multiple prompts. Its call ID identifies the call. The post-hook result is replaceable text, with no documented
  mapping from each prompt to a child UUID. Don't parse it. `send_message` doesn't specify a UUID format for
  `Recipient`. `manage_subagents` can take `ConversationIds` for management operations, but its arguments don't confirm
  delivery, reuse or termination.
- A child's `Stop` reports the end of an execution loop. A hook can even request continuation. On the parent,
  `fullyIdle: false` can mean a background command is still running. It doesn't identify a child. `true` covers the
  agent, background commands and asynchronous tasks. The reference doesn't say whether that includes subagents. No hook
  here identifies an outstanding approval. A tool about to run may never need one.
- A timed-out user hook can lose an event while execution continues. The reference gives no complete roster, replay
  guarantee or generation marker that would separate delayed reports from fresh work after a supervisor or app restart.
  `executionNum` counts execution attempts. It cannot establish freshness across reconnects.

Don't carry the native fields over to [portable plugin hooks](https://antigravity.google/docs/build-plugins/). Their
`session_id` names the root even for a child's tool. They omit child starts and limit Stop to normal top-level
completion.

### Why the existing capture hook can't supply the rows

Farhelm's opt-in Antigravity terminal integration installs a global plugin under `~/.gemini/config/plugins/farhelm/`
(`agent_kind/antigravity.rs` and `persistent_hooks.rs`). SessionStart and Stop call the stable forwarder without
`--announce`, credentials or a session ID in the files. Disabling setup leaves the files in place. A globally enabled
plugin can therefore run outside the intended session. Launch must work without it.

The reporter in `crates/farhelm/src/hook.rs` rejects marked children, but its Antigravity parser supplies no child
marker and ignores the root ID. It answers with `{}` even on failure. The supervisor's `hook_report.rs` keeps only the
latest Antigravity report per session. A same-process child can overwrite the parent's report before the terminal
integration checks the transcript and rejects the child. A single slot can't preserve concurrent activity or recover
missed events. Keep it separate. Direct sessions get their restart identity over the protocol and refuse hook capture
even if that plugin runs.

Farhelm currently ignores updates with a known different session ID and cancels such permission requests. Changing the
initialization flag alone would lose child activity. Only an outstanding protocol permission request puts the ACP
session in Waiting at the supervisor. The app separately shows blocked sessions as Waiting. Preserve the actual request
and choices. Treat activity as untrusted display data, never as permission to act. Farhelm's own reattachment can
recover recorded state, but cannot reconstruct events the agent never supplied.

### What transfers to other harnesses

The [Codex app-server](https://learn.chatgpt.com/docs/app-server) v2 API separates a collaboration call from the thread
that can outlive it. Associate a prompt only with an explicit target or new thread ID. Loaded threads can report status
changes without a message. Use the thread, turn and item on the approval request. After a gap, `thread/read` can check a
known thread's status. `notLoaded` leaves its outcome unknown. With experimental APIs enabled, `thread/list` can filter
by `parentThreadId` for children or `ancestorThreadId` for descendants. Resuming the parent alone doesn't guarantee that
list or redelivery of child requests.

The [Claude Agent SDK for TypeScript](https://code.claude.com/docs/en/agent-sdk/typescript) reports `local_agent` tasks.
SDK 0.3.292+ distinguishes runs of one `task_id` by `run_id`. Use `tool_use_id` for the call link when present. A
background task can outlive the call and report tools via `task_progress` without an assistant message. Use
`canUseTool`'s optional `agentID` for permission origin. With that SDK and Claude Code 2.1.203+, `reinitialize()` on a
running CLI can redeliver pending requests and refresh the background task set. The explicit pending-request list
requires 2.1.268+. Deduplicate by request ID. The snapshot excludes foreground work. Reset the set on CLI restart.

### Decisions before planning pinned rows

Continue the transcript and timing work on their own evidence. Revisit rows when the target version exposes ACP children
with current state. [Subagents stabilized](https://agentclientprotocol.com/announcements/subagents-stabilized) on
2026-11-20. Reassess before negotiating [ACP v2 Preview](https://agentclientprotocol.com/announcements/acp-v2-preview),
where clients must handle children even though agents still choose whether to expose them. Check support in the
integration (R-48XTJ) and handle child requests before advertising the capability. Don't require assignment links to
show a confirmed active child.

The alternative for review is whether a best-effort record of observed child activity would be useful even though it
can't say who's still working. The recommendation is to skip it. It would need an approved source of events. The
terminal opt-in doesn't authorize ACP setup (R-C30Z4). No workspace writes, trust changes, new Settings switch,
persistent plugin or edits to vendor configuration or records are authorized. A documented one-launch option that left
vendor state alone would avoid persistent installation, but wouldn't fix lost events. Bring any new setup or exception
to the maintainer before planning it.

## Review of antigravity-acp-interface-audit

- **Landed PRs:** [#5845](https://github.com/scode/farhelm/pull/5845/changes).
- **What was learned:** Completed ACP `execute` tool calls do not guarantee exit code 0 (only that the tool call
  finished), so `antigravity-acp-turn-transcript` keeps completed commands expanded by default. The audit also found
  that Farhelm's Antigravity adapter watches only the deprecated `modes` interface while ignoring ACP's newer
  `configOptions` `mode` option, sends mid-turn steering prompts by synthesizing a turn split and ignoring the earlier
  reply, and delivers Farhelm's system instructions through the undocumented `_meta.antigravity.systemPrompt.append`
  key.
- **Decision (2026-12-21):** **Continue** (`Status: open`), keeping `antigravity-acp-turn-transcript` and
  `antigravity-acp-turn-timing` moving, with explicit maintainer-approved exceptions to preserve working functionality:
  - **Keep mid-turn steering:** Do not remove mid-turn steering or switch to queueing prompts. Accept the discarded
    earlier prompt reply and mid-turn clock split until ACP v2 provides proper turn steering.
  - **Keep `_meta.antigravity.systemPrompt.append`:** Keep sending Farhelm's system instructions this way so basic
    instruction delivery does not break; migrate to standard ACP `systemPrompt` append later once Antigravity actually
    advertises support for it (tracked in `TODO.md` under `## Plan follow-ups`, outside this effort).
  - **Migrate mode observation/switching to `configOptions`:** Capture one focused TODO in `TODO.md`
    (`## Plan follow-ups`, linked to this effort) to read and set Antigravity permission modes through the
    non-deprecated `configOptions` (`id: "mode"`) interface instead of relying solely on deprecated `modes`.
  - **Ignore hypothetical defensive checks:** Do not spend work on the four non-active defensive items (reopen
    `sessionId` mismatch, `initialize` `protocolVersion` assertion, live-vs-capture conversation ID format gap, and
    missing-`currentValue` fallback).

## Review of antigravity-subagent-event-contract

- **Landed PRs:** [#5844](https://github.com/scode/farhelm/pull/5844/changes).
- **What was learned:** Neither ACP v1 nor Antigravity hooks support reliable live subagent tracking today: Google makes
  no commitment to emit ACP child updates even when opted in, and hooks can drop events on timeout, cannot attribute
  children to delegation prompts without parsing free text, offer no way to recover active children after reconnect or
  restart, and would require an unauthorized ACP hook setup (`R-C30Z4`).
- **Decision (2026-12-21):** **Continue** (`Status: open`) with no new subagent TODOs. Keep Antigravity subagent
  delegation visible as a regular tool call, skip any best-effort hook-based activity strip, keep
  `antigravity-acp-turn-transcript` and `antigravity-acp-turn-timing` moving, and revisit pinned subagent rows when
  Google documents live child state and reconnect recovery (or ACP v2) or when direct Codex support is planned.

## Review of antigravity-acp-turn-transcript

- **Landed PRs:** [#5848](https://github.com/scode/farhelm/pull/5848/changes),
  [#5849](https://github.com/scode/farhelm/pull/5849/changes).
- **What was learned:** The protocol-neutral turn header, exploration grouping, inline drawer expansion, and
  details-first approval/draft layout fit cleanly at the 720×560 minimum window with visible-only hotkey/click
  enforcement. Completed Antigravity commands stay open by default because ACP does not guarantee exit code 0 on
  completion (confirmed by the interface audit), while the confirmed-success folding path is ready for harnesses that
  supply explicit exit confirmation. Voice dictation later integrated its recording bar into the same permission/draft
  layout budget, so the brief's post-dictation voice-layout step is complete.
- **Decision (2026-12-21):** **Continue** (`Status: open`) with no new TODOs yet. Let `antigravity-acp-mode-config`
  land, then run the brief's opt-in live Antigravity trial before planning direct Codex support.

## Review of antigravity-acp-turn-timing

- **Landed PRs:** [#5855](https://github.com/scode/farhelm/pull/5855/changes),
  [#5857](https://github.com/scode/farhelm/pull/5857/changes),
  [#5858](https://github.com/scode/farhelm/pull/5858/changes).
- **What was learned:** Per-block reply ages (with local-time hover) and live/frozen turn, tool, and approval durations
  work cleanly across reattachment and supervisor restarts using checkpoint format 5 and protocol version 110, omitting
  unavailable times on replay and lost-output turns. Active voice recording shares the view's one-second clock when
  listening so its timer stays smooth beside a finished reply. Wall-clock elapsed durations still include time a
  Tensorlake sandbox spends frozen during an idle suspension, and sessions restored from pre-format-5 supervisors that
  dropped an oversized message mid-turn cannot reliably distinguish that loss from ordinary warnings.
- **Decision (2026-12-21):** **Continue** (`Status: open`) with no new TODOs yet. After `antigravity-acp-mode-config` is
  reviewed, run one opt-in live Antigravity trial (parallel tools, failed command, approval, `/clear`, reconnect) to
  verify real-world event cadence, pacing, and mode confirmation, then plan direct Codex support in one sitting as
  separate plans (core launch/interaction/recovery first, then richer Codex-specific activity/subagents). Keep pinned
  subagent rows deferred as previously decided.

## Review of antigravity-acp-mode-config

- **Landed PRs:** [#5860](https://github.com/scode/farhelm/pull/5860/changes).
- **What was learned:** Antigravity (ACP) permission modes now read and switch exclusively through ACP's `configOptions`
  (`id: "mode"`) across new sessions, Restart, reopened conversations, and `/clear`, with strict Guarded confirmation
  (`auto` or `default`) and best-effort keyword YOLO latching, while keeping formats 1–5 checkpoint adoption intact.
  Live verification against `agy acp` 1.6.1 during review confirmed no drift: the full Farhelm supervisor `acp_base`
  drift test passed (Guarded `session/new`, turn 1, Restart via `session/resume`, and recall turn; recorded run
  `8a0df925-9e62-4c95-96a5-dcae2db6ed79`), and a direct wire probe (Guarded and YOLO) confirmed `agy acp` 1.6.1 returns
  full `configOptions` with `id: "mode"` and `currentValue` on `session/new`, `session/resume`, `session/load`, and
  `session/set_config_option` replies (offering `default`, `accept-edits`, and `plan`; `auto` was unavailable on the
  test host without the OS sandbox, so Guarded confirmed `default`).
- **Decision (2026-12-21):** **Pause** (`Status: paused`) with no new TODOs. Every planned Antigravity piece of this
  effort is now on `main`; pause here so the maintainer can try the finished Antigravity (ACP) experience in real use
  and see what issues come up before moving on to direct Codex support.

## Review of direct-agent-turn-layout

- **Landed PRs:** [#5887](https://github.com/scode/farhelm/pull/5887/changes),
  [#5888](https://github.com/scode/farhelm/pull/5888/changes),
  [#5890](https://github.com/scode/farhelm/pull/5890/changes),
  [#5893](https://github.com/scode/farhelm/pull/5893/changes).
- **What was learned:** The redesigned direct-agent conversation pane establishes tinted prompt bands, distinct replies,
  nested tool details, quiet handling of routine `session_info_update` notices, and compact approval/recording layouts
  down to 720×560. Open tool rows still wrap titles at 60% width when paired with a short status (narrowed later by
  `direct-agent-command-folding`), and the header spacing nit was superseded when `direct-agent-pinned-spinner` moved
  the header above the editor.
- **Decision (2026-12-22):** **Continue** (`Status: open`) with no new TODOs now. Let `direct-agent-reply-tables` finish
  and land, then do the combined Mac walkthrough before planning direct Codex support.

## Review of direct-agent-voice-prompts

- **Landed PRs:** [#5895](https://github.com/scode/farhelm/pull/5895/changes),
  [#5897](https://github.com/scode/farhelm/pull/5897/changes).
- **What was learned:** Sent voice recordings now collapse into a single expandable row (revealing Farhelm's generated
  instruction and the unshortened clickable audio path on open) while keeping user-typed text visible and preserving
  recording metadata across queueing, retraction, recall, reconnect, and supervisor restart (protocol 112, checkpoint
  format 6). Physical Mac microphone dictation remains for the combined walkthrough.
- **Decision (2026-12-22):** **Continue** (`Status: open`) with no new TODOs now. Let `direct-agent-reply-tables` finish
  and land, then include live Mac microphone dictation in the combined walkthrough.

## Review of direct-agent-readable-replies

- **Landed PRs:** [#5896](https://github.com/scode/farhelm/pull/5896/changes),
  [#5898](https://github.com/scode/farhelm/pull/5898/changes).
- **What was learned:** Replies now render Markdown quotes, italics, and labelled links with click-to-reveal disclosure
  for shortened paths and mismatched destinations, while keeping opened voice-prompt paths unshortened. Folded tool
  titles currently use a fixed 17-character path budget regardless of pane width, to be judged during the combined
  walkthrough.
- **Decision (2026-12-22):** **Continue** (`Status: open`) with no new TODOs now. Let `direct-agent-reply-tables` finish
  and land, then evaluate the 17-character path shortening in the combined walkthrough.

## Review of direct-agent-command-folding

- **Landed PRs:** [#5915](https://github.com/scode/farhelm/pull/5915/changes).
- **What was learned:** Completed Antigravity commands now fold automatically to one line with line count,
  `exit unknown`, and duration (no success mark), leaving running, failed, cancelled, incomplete, and user-rejected
  commands open and exposing tool status to screen readers.
- **Decision (2026-12-22):** **Continue** (`Status: open`) with no new TODOs now. Let `direct-agent-reply-tables` finish
  and land, then check completed, failed, and rejected commands in the combined walkthrough.

## Review of direct-agent-pinned-spinner

- **Landed PRs:** [#5916](https://github.com/scode/farhelm/pull/5916/changes),
  [#5918](https://github.com/scode/farhelm/pull/5918/changes),
  [#5919](https://github.com/scode/farhelm/pull/5919/changes).
- **What was learned:** One compact line pinned above the editor replaces the top turn header and `Agent ready` row with
  a 4 Hz moving dot spinner from Enter (`Sending`) through quiet stretches, steady amber waiting on approvals, and fixes
  for waiting-between-turns, permanent disconnect clocks, and hidden-tab redraws. Measurements showed that every 4 Hz
  redraw rebuilds the entire direct-agent conversation (72% of a core at 400 entries and 98% at about 8,000 entries even
  without dots in an optimized build with debug checks on), forcing the spinner down from 10 Hz to 4 Hz and exposing a
  real architectural redraw problem that needs a dedicated fix.
- **Decision (2026-12-22):** **Continue** (`Status: open`) with no new TODOs now. Incorporate the direct-agent
  conversation redraw CPU problem into this effort to design an architectural fix later, let `direct-agent-reply-tables`
  finish and land, and then do the combined Mac walkthrough before planning direct Codex support.

## Review of direct-agent-reply-tables

- **Landed PRs:** [#5922](https://github.com/scode/farhelm/pull/5922/changes),
  [#5924](https://github.com/scode/farhelm/pull/5924/changes),
  [#5927](https://github.com/scode/farhelm/pull/5927/changes),
  [#5928](https://github.com/scode/farhelm/pull/5928/changes),
  [#5932](https://github.com/scode/farhelm/pull/5932/changes),
  [#5933](https://github.com/scode/farhelm/pull/5933/changes),
  [#5940](https://github.com/scode/farhelm/pull/5940/changes),
  [#5951](https://github.com/scode/farhelm/pull/5951/changes).
- **What was learned:** Antigravity (ACP) Markdown tables now render as aligned, horizontally pannable columns with
  sticky headers, edge arrows, and whole-table TSV copy, completing every planned piece of the visual redesign phase.
  Landing fixed fractional-scale Linux link hits, scrollbar drag leaks on session hide/dim, and two quadratic/per-cell
  slow spots. Trackpad panning thresholds (`1.5×` sideways-to-down, `6 px` minimum) and allowing swipes started over
  plain text to pan a table scrolling under the pointer remain synthetic guesses to judge on a real Mac trackpad. Large
  tables also redraw ~3× slower than plain text (~129 ms at 200 rows, ~0.86 s at 2,000 rows, even when scrolled off
  screen), compounding the existing full-conversation redraw CPU problem recorded under "Redraw CPU on long
  conversations" above.
- **Decision (2026-12-22):** **Pause** (`Status: paused`) with no new TODOs. Incorporate the large-table redraw numbers
  into the brief's "Redraw CPU on long conversations" section so they are addressed together later, and pause here for
  the combined Mac walkthrough with a real Antigravity session before planning a follow-up polish/redraw-CPU pass or
  direct Codex support.

## Review of direct-agent-compact-work-groups

- **Landed PRs:** [#6039](https://github.com/scode/farhelm/pull/6039/changes),
  [#6043](https://github.com/scode/farhelm/pull/6043/changes),
  [#6045](https://github.com/scode/farhelm/pull/6045/changes),
  [#6047](https://github.com/scode/farhelm/pull/6047/changes).
- **What was learned:** Everything the agent does between two messages is now one closed row, as in the approved mockup.
  In the executor's test, redrawing a long stretch of finished work went from about half a second to about a millisecond
  while the row is closed, so what remains of the redraw cost under "Redraw CPU on long conversations" is mostly long
  answers, large tables and opened work. After a damaged message from the agent the row can be slightly wrong. The
  maintainer left the row alone and asked for a warning in every turn that lost a possible message, as an Immediate TODO
  of its own outside this effort.
- **Decision (2026-12-23):** **Continue** (`Status: open`) with no new steps. Let the questions plan land. The
  maintainer then starts using these sessions as their daily driver and decides what comes next from that. They want the
  basic experience in good shape before more agents get this view, since each one is likely to make later changes to the
  experience more expensive.

## Review of direct-agent-pinned-turn-time

- **Landed PR:** [#6050](https://github.com/scode/farhelm/pull/6050/changes).
- **What was learned:** The turn's time now sits beside "Working", and a tool call that has been open for six seconds
  shows its own time. Everything this needed was already in what the session sends the desktop app, so other agents can
  get the same line if they report when turns and calls start. In the narrowest pane (320 px), with a plan showing, the
  text can change size during a turn, by calculation from 14 points to about 12 or 11. The maintainer leaves that alone,
  because such a small window is outside reasonable use and not worth much complexity. When several calls run at once,
  the call's time can jump as the line switches between them. Whether that is distracting is still to be seen in real
  use.
- **Decision (2026-12-23):** **Continue**, the same decision as for direct-agent-compact-work-groups above, with no new
  steps.

## Review of direct-agent-antigravity-questions

- **Landed PRs:** [#6059](https://github.com/scode/farhelm/pull/6059/changes),
  [#6060](https://github.com/scode/farhelm/pull/6060/changes),
  [#6061](https://github.com/scode/farhelm/pull/6061/changes),
  [#6065](https://github.com/scode/farhelm/pull/6065/changes).
- **What was learned:** Antigravity (Farhelm) sessions now show structured question forms in place of the prompt editor
  for single-choice, multi-choice, text, number, and boolean questions, with multi-step review screens and preservation
  across reconnects and restarts. Everything ran on Linux against a scripted stand-in; real Antigravity and Mac
  verification was skipped per the maintainer's review instruction. Two standalone follow-ups remain from the review:
  allowing ordinary line breaks in suggested default answers for multi-line plain-text fields, and making the three host
  install/update/uninstall tests (`debug_farhelm()` callers) fail loudly instead of silently skipping when `farhelm` is
  not built (commit `d827e57d0` / `#6196` already fixed the Rust 1.100 ancestor walk). Dimming blocked `Submit`,
  `Decline`, and `Cancel question` buttons and explaining open approval dialogs is tracked under the
  `permission-request-blocked-reason` follow-up.
- **Decision (2026-12-26):** **Pause** with no new effort-linked TODOs. Keep `Status: open` for now because
  `direct-agent-adaptive-table-widths`, `direct-agent-compact-prompt`, and `direct-agent-viewport-rendering` still await
  review and `direct-agent-codex` remains held in the queue. Captured the two standalone follow-ups in `TODO.md`
  (`## Immediate`, outside this effort).

## Review of direct-agent-compact-prompt

- **Landed PRs:** [#6106](https://github.com/scode/farhelm/pull/6106/changes),
  [#6107](https://github.com/scode/farhelm/pull/6107/changes).
- **What was learned:** Short conversations now sit directly above the prompt, reported Model, Effort, and Permissions
  values sit labeled on the top rule joined to the draft by a green elbow and steady green block caret, and the idle
  `Ready` row is gone. The silent 0.4-second post-move click pause on the slash menu stays as is, and using
  `TextareaState::cursor_layout` for wrap-boundary caret placement stays covered by its upgrade test so the revisit
  reminder in `TODO.md` can be retired. Because the fallback keyboard hint disappears whenever an agent reports settings
  or queued prompts, the upcoming Codex plan needs explicit on-screen and screen-reader cues showing that `Enter` steers
  the active turn and `Ctrl+Enter` queues.
- **Decision (2026-12-26):** **Continue** (`Status: open`) with no new effort-linked TODOs. Retire the wrap-boundary
  caret revisit entry in `TODO.md`, add the busy-prompt steering/queue shortcut visibility requirement and the Codex
  streaming-cadence check below to held `plans/queue/direct-agent-codex.md`, wait for the prerequisite prompt-management
  and slash-menu plans (`stop-first-then-clear`, `keep-typed-messages`, `slash-menu-keeps-the-pick`) to land before
  unholding Codex, and use that waiting window for a brief Mac spot-check of the newly landed Antigravity changes
  (VoiceOver, turning VoiceOver off, everyday Mac utilities vs. the sticky full-render fallback, and divider-drag feel).

## Review of direct-agent-adaptive-table-widths

- **Landed PRs:** [#6110](https://github.com/scode/farhelm/pull/6110/changes),
  [#6111](https://github.com/scode/farhelm/pull/6111/changes).
- **What was learned:** Reply tables now adapt column widths as rows arrive and refit cleanly on closure and resize
  while holding automatic moves during drags, selection, link presses, and panning. The single narrow-pane edge case
  (one long early value holding extra width) stays as is unless real Mac use surfaces a problem.
- **Decision (2026-12-26):** **Continue** (`Status: open`), the same consolidated effort decision as for
  `direct-agent-compact-prompt` above, with no new effort-linked TODOs.

## Review of direct-agent-viewport-rendering

- **Landed PRs:** [#6118](https://github.com/scode/farhelm/pull/6118/changes),
  [#6119](https://github.com/scode/farhelm/pull/6119/changes),
  [#6130](https://github.com/scode/farhelm/pull/6130/changes),
  [#6134](https://github.com/scode/farhelm/pull/6134/changes).
- **What was learned:** Drawing only visible rows and a one-viewport buffer brought redraws of a 2,000-row table from
  about 283 ms down to about 5 ms and an 8,000-line conversation from about 480 ms down to about 1.3 ms while keeping
  screen readers, selection, copying, and scroll anchors intact. Two items carry forward without new effort TODOs:
  checking on a real Mac whether everyday Mac utilities trip the sticky `accesskit_macos::SubclassingAdapter`
  full-render fallback and checking divider-drag feel during the waiting window, and adding a measurement of Codex's
  output-chunk size, cadence, and streaming responsiveness in a long conversation to held
  `plans/queue/direct-agent-codex.md`.
- **Decision (2026-12-26):** **Continue** (`Status: open`), the same consolidated effort decision as for
  `direct-agent-compact-prompt` above, with no new effort-linked TODOs.

## Review of direct-agent-codex

[#6988](https://github.com/scode/farhelm/pull/6988/changes),
[#6990](https://github.com/scode/farhelm/pull/6990/changes),
[#6995](https://github.com/scode/farhelm/pull/6995/changes),
[#6996](https://github.com/scode/farhelm/pull/6996/changes),
[#6998](https://github.com/scode/farhelm/pull/6998/changes),
[#7000](https://github.com/scode/farhelm/pull/7000/changes), [#7002](https://github.com/scode/farhelm/pull/7002/changes)

Codex can use the destination host’s sign-in in the conversation view. Enter steers the active turn and Ctrl+Enter
queues a separate prompt. Terminal Codex remains the default.

Approved 2026-12-28. The approval covers the landed plan. The effort stays open, with no new work requested.

## Review of remove-prompt-strip-exp

[#7052](https://github.com/scode/farhelm/pull/7052/changes)

Removing the experimental label from the prompt strip leaves more room for settings. The launcher still identifies
experimental interfaces.

Approved 2026-12-28. The effort stays open under the same decision.

## Review of codex-model-confirm-and-notices

[#7058](https://github.com/scode/farhelm/pull/7058/changes),
[#7061](https://github.com/scode/farhelm/pull/7061/changes), [#7062](https://github.com/scode/farhelm/pull/7062/changes)

The accepted model and effort can appear immediately. During an active turn, “Next turn” distinguishes that choice from
the model running now. Confirmation for Restart comes when a turn starts.

Approved 2026-12-28. The effort stays open under the same decision.

## Follow-up to the Codex review

On 2026-12-28 the maintainer chose to investigate typing and scrolling in long chats while Codex streams a reply. The
earlier measurement combined a keystroke with processing output. It didn't say how long the keystroke took to appear.
Use an automated comparison to isolate the cost of history and incoming output before choosing a fix. Check what
grouping updates does to responsiveness, including how soon corrections and approval requests appear. Record the results
and remaining questions here.

## Investigation for `measure-codex-input`

In this replay, long chats cost most when new text arrived. Typing alone and scrolling alone did no transcript layout or
reply parsing at either size. Even with no input, four separate updates to the last reply made four passes over the
history. Delivering the same updates together cut that to one pass, at the expense of waiting for the group.

### CPU per input opportunity

These are median / p95 milliseconds of **thread CPU** for the whole sequence through executor drain. Each cell has 60
samples on one optimized build on one Linux worker. Run the transcript benchmarks in `.agents/validation.md` with
`test(/rendering::benchmark_plain_/)`. Both fixtures use the real text system and draw only rows in reach. Each
comparison starts in a fresh window after attaching the same history, focusing the editor, typing a short draft and
drawing a frame. Typing follows the last reply. For the wheel, start 400 pixels back and scroll up another 40 pixels per
sample. The output-only controls start in the corresponding position and stay there or keep following.

| Work                             |  400 entries | 8,000 entries |
| -------------------------------- | -----------: | ------------: |
| Typing alone                     |  1.53 / 2.64 |   3.15 / 3.93 |
| Following, separate output alone |  6.08 / 8.63 | 38.01 / 48.79 |
| Typing + separate output         | 8.41 / 10.30 | 34.18 / 43.87 |
| Following, grouped output alone  |  2.03 / 2.30 |  8.75 / 11.69 |
| Typing + grouped output          |  3.46 / 4.21 |  8.92 / 13.06 |
| Wheel alone                      |  1.39 / 1.99 |   1.73 / 2.30 |
| Detached, separate output alone  |  6.28 / 8.09 | 29.33 / 39.05 |
| Wheel + separate output          |  8.05 / 9.83 | 33.98 / 40.01 |
| Detached, grouped output alone   |  1.59 / 1.94 |  9.21 / 11.16 |
| Wheel + grouped output           |  3.12 / 3.49 |  8.48 / 10.95 |

Each matched sample gives one chance to type a letter or turn the wheel, then four output slots. The controls omit
either the input or all output. The synthetic active turn allows steering. Four bytes arrive per slot with a newline in
every fortieth update. Each update has a fresh revision of the same reply. For separate delivery we drain after each
update. For grouped delivery we queue all four in order before draining. Both deliver 960 bytes in 240 events over 60
opportunities. No time passes on a simulated clock in the CPU loop. No change to Farhelm's scheduling.

The original paired benchmark uses default metadata, one update before each input and a different starting draft and
reply. Typing with that one update took 3.24 / 3.70 ms at 400 and 10.45 / 12.14 ms at 8,000. The corresponding wheel
measurements were 3.23 / 4.20 and 10.46 / 13.43 ms. Keep it separate. Neither set of figures measures how long a
physical keypress took to appear.

### Where history matters

The last ordinary typing sample with four separate updates read 1,600 items at 400 entries and 32,000 at 8,000. It built
300 rows in both cases across five passes including the edit. Grouping gave two passes, 400 and 8,000 items read
respectively, and 120 rows built in both cases. Across all 60 typing samples at 8,000 entries, reads fell from 1,920,000
to 480,000. Output alone had the same reads and went from 240 to 60 passes. Typing alone built 60 rows per pass. Wheel
input alone also skipped history reads, matching, comparisons and reply parsing.

For example, at 8,000 entries the last two grouped samples with typing compared 8,007 then 8,008 rows and parsed 195,478
then 195,494 reply bytes as the last update added a line. With wheel input the same samples also matched 7,911 then
7,910 items to retain the reading position. Following the end required no such matches.

Adding just 16 bytes to the open reply made the desktop parse the earlier replies again too. In `direct_agent`,
`Transcript::layout` counts the items it walks and `reply_into` counts the bytes handed to the reply parser.
`Geometry::follow` compares old and new rows, and `refresh_rows` checks rows outside the unchanged prefix for reusable
sentences. Finding a surviving row for a detached reader walks paired item positions in `survivor`. The view builds
elements for rows in reach. That limits drawing work while leaving the earlier walks intact.

Reusing parsed replies alone would still leave work across the history. On a change, `refresh_rows` rebuilds the clocks
and `Clocks::read_row` formats ages even for replies outside the viewport. In the last output-only sample while
following, the time counter went from 227 at 400 entries to 4,027 at 8,000 with grouped delivery, and from 911 to 16,111
with separate updates. Typing alone showed 30 at both sizes. `Index::place` also adds up heights across the rows when
rebuilding their positions. The table doesn't measure that separately.

Counts identify work that grows with history. They can't tell us the time spent in each function, and subtracting
medians of separate runs wouldn't isolate a keypress.

### When changes appeared

A separate replay with the window driver kept the same limited drawing range and presented one test frame per step. Here
the first output arrived before input. With either delivery schedule and either history size, the edited draft or
movement of a visible prompt appeared by the first explicit presentation after input, even with an event waiting outside
the stream. The wheel probe ends there. While following the reply we then sent a correction replacing that same reply, a
permission request and more text. With individual delivery the correction and request each appeared at its own step.
Holding all four events until the last step delayed the correction by two presented frames and the request by one. The
final text included the continuation and the draft survived. The answers were visible but still guarded. The 400 ms
guard starts at presentation, so its duration comes on top of any wait to show the request. The probe never answered.

### What remains open

The table records the first run with the input probe inside a pending group. In an earlier run with the same CPU loop
and a different untimed probe, typing alone at 8,000 took 2.00 / 2.37 ms and typing with separate updates took 30.09 /
32.38 ms. The work counts agreed across runs. In both runs, input alone was slower at 8,000. The median increase for
typing varied between 0.50 and 1.62 ms, and for scrolling between 0.12 and 0.34 ms. The counters don't explain that
difference. Is it repeatable with the order reversed? Only in the run shown in the table did some output-only medians
exceed those with input. The samples are too noisy to conclude that typing makes output faster.

The replay starts after projection. It seeds the desktop history directly. The three-choice request exercises the
desktop's approval display and says nothing about which requests Codex supports. The replay can't tell us about actual
Codex timing, input already queued behind a busy frame, or when the display lights up. The samples are consecutive, with
growing replies and a moving reader. The synthetic delay is in frames and has no measured millisecond equivalent. How
often does real output already arrive together? Can Farhelm reuse unchanged rows while preserving scroll position and
showing corrections and requests immediately? I would measure that narrow alternative before introducing any wait for
more output.

## Review of prompt-strip-agent-name

[#7120](https://github.com/scode/farhelm/pull/7120/changes) The prompt identifies the agent even while its settings are
loading. Approved.

## Review of indent-work-summaries

[#7127](https://github.com/scode/farhelm/pull/7127/changes) Expanding a stretch of work keeps the surrounding replies
aligned. Approved.

## Review of codex-context-meter

[#7128](https://github.com/scode/farhelm/pull/7128/changes) The percentage by the prompt estimates context use from the
last call. Approved.

## Review of measure-codex-input

[#7159](https://github.com/scode/farhelm/pull/7159/changes) Typing alone skipped most history work. Small additions to a
growing reply repeated it, and holding updates back delayed corrections and approvals. Approved.

Continue with one Plan follow-ups item. Compare reuse of unchanged replies and timing information at 400 and 8,000
entries, reverse the typing-only test order and check tables, reading position, selection, memory and immediate
corrections and approvals. Ship in this step if the savings are substantial, behavior matches a full rebuild and the
implementation stays simple. Otherwise record the measurements and stop. The replay cannot establish real
keyboard-to-display latency.

## Review of visible-quit-warnings

[#7151](https://github.com/scode/farhelm/pull/7151/changes) History by itself no longer prompts on quit. Approved. Plan
the confident follow-ups in Plan follow-ups. Name filtered sessions by title and host when known, and let people copy
local drafts and recoverable messages from Session unavailable with their delivery status. Leave tracking hidden
sessions, conflicting launch reports and partial answers out of this step.

## Review of direct-agent-web-labels

[#7122](https://github.com/scode/farhelm/pull/7122/changes) and
[#7125](https://github.com/scode/farhelm/pull/7125/changes) let you check and open links in replies. Approved as landed.
On Mac, a failed lookup for a localhost link can leave only Copy link. We have no evidence that this happens often
enough to justify extra retry logic. Continue with the chat display experiment agreed above.

## Investigation for `reuse-chat-formatting`

Keep the current renderer. Reusing formatted replies cut parsing and time formatting, but the CPU timings were
inconclusive. After typing in a long plain conversation, the experiment used about 7 MiB more memory (under 2%).

### What ran

The experiment copied the rows, positions and tables before the final reply when one append extended it. It parsed that
whole reply again since one line can turn earlier lines into a table. A trim, correction, fold, active thought or missed
generation took the full layout path. It compared actual timing inputs and kept unchanged widths and deadlines, checking
due times and recomputing clock cadence. A stream switch or backward clock forced a fresh reading. There was no second
history or delay to collect updates.

Run the ignored `rendering::benchmark_reuse_` tests with release nextest and `--no-capture` on the GUI library. The
committed tests exercise the full rebuild. We left the experiment and its separate checks out of the repository. We ran
the same replay with and without the experimental changes on one Linux worker, once in each order. Each streaming case
got a fresh process, real text layout and 60 samples. Each sample typed one letter at the end or scrolled up while
reading earlier replies, then delivered four separate four-byte updates. Each got its own pass, five passes including
input. Two earlier replies in the table cases each contained a four-column table with 40 body rows. Typing alone ran
long history first, then short in the same process, reversing the earlier investigation's order.

### Results

Median / p95 milliseconds of thread CPU per sample, in run order. These exclude setup and cannot tell us how long a
keystroke takes to reach the display.

| Action        | Entries |        Full 1 |        Reuse 1 |       Reuse 2 |        Full 2 |
| ------------- | ------: | ------------: | -------------: | ------------: | ------------: |
| Type, plain   |     400 |  8.06 / 10.00 |  13.11 / 21.04 |  7.51 / 11.47 | 23.70 / 34.73 |
| Type, plain   |    8000 | 28.67 / 34.01 |  49.15 / 64.91 | 25.53 / 37.15 | 43.54 / 56.76 |
| Type, tables  |     400 | 14.06 / 16.71 |  37.66 / 58.24 | 19.91 / 31.31 | 24.69 / 39.92 |
| Type, tables  |    8000 | 51.15 / 65.75 | 85.50 / 120.17 | 37.91 / 47.25 | 64.30 / 96.22 |
| Wheel, plain  |     400 |  9.44 / 13.50 |  24.31 / 36.04 |  7.79 / 11.25 | 11.93 / 25.63 |
| Wheel, plain  |    8000 | 41.46 / 50.27 |  47.81 / 70.80 | 27.98 / 37.71 | 39.46 / 55.28 |
| Wheel, tables |     400 | 26.57 / 38.24 |  29.29 / 50.33 | 14.28 / 21.45 | 16.79 / 34.21 |
| Wheel, tables |    8000 | 57.36 / 85.13 | 66.69 / 102.58 | 37.78 / 46.65 | 56.34 / 78.06 |
| Type alone    |    8000 |   2.43 / 3.14 |    4.41 / 5.80 |   2.04 / 2.77 |   2.69 / 5.79 |
| Type alone    |     400 |   2.46 / 3.64 |    4.60 / 6.71 |   1.63 / 2.31 |   2.35 / 4.29 |

All eight streaming medians favored the first build in each pair. Even typing alone at 8,000 entries ranged from 2.04 to
4.41 ms despite doing the same work in both builds. Neither history size was consistently faster. Only Reuse 2 ran
without a fresh compile. We can't tell how much of the timing difference came from run conditions.

The work counts repeated exactly. Over 60 samples typing at 8,000 plain entries, reuse reduced reply bytes parsed from
46,803,840 to 127,440 and times formatted from 968,697 to 8,697. Both builds still compared 1,921,074 rows and built
18,000. Scrolling through the long history with tables still matched 1,916,072 items to keep the reader's place. The
counters don't charge copying earlier rows as parsing.

With the chat still open after typing at 8,000 plain entries, resident memory reached 432,592 and 432,036 KiB for full
rebuilds and 439,244 and 439,492 KiB for reuse. Across all eight long streaming runs per build, growth from the initial
open window was 132–292 KiB for full rebuilds and 3,308–7,020 KiB for reuse. At 400 entries the ranges were 208–480 and
376–828 KiB. These are process readings, including allocator effects. They don't establish a leak.

Separate checks compared cached rows with a fresh layout through an offscreen table change and an earlier correction.
The reader kept their place and the selection survived only the edit below it. An approval appeared on the next
presentation and kept its input guard as output continued. Clock checks covered changed observations, shared deadlines,
width changes, stream switches and rollback.

### Open questions

How much CPU goes to copying, comparing and finding the reader's place? Would any of it matter for input on a real
display? This experiment can't separate those costs. It also leaves a single very large growing reply expensive. Stop
here unless a trace of a slow interaction gives a reason to pursue one of those costs.

## Investigation for `claude-host-proof`

**The study shipped tests only.** The experiment used dummy credentials and an artificial local endpoint. A successful
denial tells us nothing about subscription eligibility, billing or classifier behavior. In an earlier isolated run,
synthetic prompts reached a second local endpoint. No real account or external service received them. The published
denial fixture does not reproduce the routing observation. The narrowed study stopped further routing experiments. The
plan's log names two profiles that did this. One had a redirect in the project and the other wrapped only the Claude
executable. The exact settings and steps weren't published, although the study's decision asked for them. Treat the
observation as unverified until a separately authorized assessment reproduces it.

### What ran on Linux

Run `python3 -B scripts/run-harness-drift.py --claude-host-proof` with the
[isolated setup and cleanup instructions](../scripts/claude-host-proof/README.md). Setup verifies the npm archives, the
SDK manifest and the executable. In the rootless container only loopback was reachable. The files had these SHA-256
digests.

| File                 | Version | SHA-256                                                            |
| -------------------- | ------- | ------------------------------------------------------------------ |
| TypeScript Agent SDK | 0.3.354 | `e1f3a9832157c94257509189f7948c1a63b5c716eb316c9fecf69f7b93730f21` |
| Claude Code          | 2.1.354 | `90de4f327e39b750d9592f5c5254b398f43b5dbc6faa91dc688b7006966ed7e5` |
| Deno                 | 2.9.10  | `33a65bff89cc744cdd766078f37b5076e0b1f3b1b3b0c18d1ef1c0025c0638c2` |

**Real SDK.** With empty setting sources, default permissions and only Write available, the launched helper initialized
without a prompt. One human input led to one pending Write. After the host client disconnected, a new client read the
checkpoint and denied the same request. The local provider saw one prompt and one tool error. No file appeared. The SDK
result listed that prompt's UUID and one denied tool. This was a live callback, not cold resume. Neither a child agent
nor a second turn was involved.

Two direct SDK controls ran without the host or wrapper. Both reported the requested mode and denied one Write. In
`default` the client answered one callback immediately. In `dontAsk` it saw no callback. Only the first tool error
carried the client's denial marker. Neither created a file. This establishes the observed difference for this pair,
without identifying every policy decision behind it.

The [TypeScript reference](https://code.claude.com/docs/en/agent-sdk/typescript) distinguishes the input UUID, the
callback request ID and the tool use ID. The answered UUID list can contain up to 64 entries. A hook can drop an input
without a result. Keep uncertainty explicit when an ID is absent. The
[approval callback](https://code.claude.com/docs/en/agent-sdk/user-input) alone cannot account for decisions made
earlier by [permission rules](https://code.claude.com/docs/en/agent-sdk/permissions).

**Fixture policy.** The untrusted helper exited before readiness without creating the provider record. Separate gate
checks rejected missing or disabled trust, home and its ancestor, unexpected profile paths and missing or misplaced
executables before an inert project module could run. A trusted control loaded it. A synthetic wrong version exercised
the same comparison as SDK initialization. Only the pinned binary ran. The initialization version arrives too late to
protect launch. These checks say nothing about Claude's own trust policy.

**Scripted peer.** Add `--scripted-only` to run locally with Rust and Deno. The real host kept a pending child decision
through client replacement, including a checkpoint inside a line with stderr between the halves. Two equal texts had
different IDs. The peer applied one denial across disconnects while bytes waited, after parsing and after application
before the receipt. Explicit repeats, conflicts, stale generations and a wrong child produced no extra effect. The
fixture never retries an uncertain write automatically. After four retained receipts an older outcome becomes unknown.
An interrupt works at the correction limit but cannot overtake bytes already queued at the host. The helper's 8192-byte
lines fit the existing runtime's 4 MiB stdout limit. The real host accepts at most 1 MiB per input. The fixture caps
four corrections at 4096 bytes total and snapshot state at 434 bytes.

After real journal eviction, the client retained a missing-history flag. Only a fresh complete snapshot could restore
the question. A withdrawal overtook a delayed sample and the stale answer had no effect. After helper death the old
checkpoint conferred no authority. The host discarded the late answer. The session owner had to stop a surviving
stand-in sleeper even after the host and socket were gone. On a disposable Linux worker,
`python3 -B scripts/claude-host-proof/run.py --scripted-only --ssh-localhost` started the host and checkpointed in one
SSH connection. After that client exited a second connection completed the denial on the same host. This checks
connection replacement, without waiting for server login cleanup.

### What remains open

The designated Mac closed SSH before prerequisites could be confirmed. It remains unverified and ineligible for rollout.
When reachable, use a disposable checkout with existing Rust, Python 3.13+ and Deno and run the scripted-only command
there. No remote installation or alternate host was used.

The study stopped further routing attempts. The maintainer subsequently removed that prerequisite in
[Direct Claude design](#direct-claude-design). Keep this result as evidence about the tested setup only. The study used
no real accounts or paid prompts and shipped no Claude integration.

The narrowed study kept the SDK to one Write per fresh query. The following questions remain open.

- Cold resume, follow-up turns, slash and mention handling, composed input and instruction replacement need a
  conversation fixture with more than one input.
- The gate deliberately admits one staged executable and an empty settings profile. It doesn't exercise noisy shell
  startup with Claude, wrapping the executable alone, bare startup, user or managed settings, hooks, MCP or missing
  login. Comparing those profiles requires a separately specified trusted profile and positive controls for each source.
  The existing noisy-shell controls use a fake agent.
- Only Write was enabled. An actual child denial needs a separate agent tool and child attribution. Real SDK withdrawal
  and CLI survival after helper death need an SDK lifecycle case. The scripted peer controls those timings and
  descendants here. Automatic permissions and model changes need independent policy evidence. Earlier unpublished
  observations included an automatic Write without a callback and a rejected model change. Neither establishes why it
  happened or what protection a user would get.

Neither this experiment nor the existing supervisor controls prove a Claude driver's checkpoint restoration.

### What carries over from Codex and Antigravity

The experiment replaces the client of a running agent host. The existing tests in
`crates/farhelm/tests/e2e/direct_agents.rs` replace the actual supervisor while a fake ACP agent runs. They check a
pending permission and a form across restart, login shell and scope wrapper noise and a visible gap followed by more
output. The gap test has no pending decision. The five selected controls passed separately on Linux. They covered a
permission across viewer disconnect and supervisor restart, queued prompts across both, the launch scope wrapper and the
gap. Four host entry tests passed too. The form and noisy login shell cases were read only. The host tests already cover
accepted input surviving disconnect, control traffic under load, checkpoint replay and eviction
(`crates/agent-host/tests/host_lifecycle.rs`, 125, 594, 685, 764). None exercises a Claude supervisor driver.

Reuse the supervisor's queue, prompt record, transcript and write-ahead delivery. On adoption it asks for `Info`, reads
from the checkpoint offset and sends only writes the host never accepted. A completed pipe write still leaves two
questions open. Did the helper apply the command? Which inputs did Claude pick up? Link each Farhelm prompt ID to its
own SDK UUID. One result can name both identical prompts or neither. Codex targets a specific turn when steering and
supplies a separate client message ID. Antigravity splits turns and can infer earlier reads from a later RPC reply.
Neither rule transfers to Claude. See `crates/farhelm-supervisor/src/direct_agent/`, `runtime.rs` (16–54, 2946),
`prompts.rs`, `codex/input.rs` (493–499) and `acp.rs` (3820–3884). The checkpoint reader currently allows a second
message ID only for Codex (`checkpoint.rs`, 681). A sibling driver needs its own creation and restore paths
(`direct_agent.rs`, 95, 144), a new checkpoint format and a distinct identity from terminal Claude. Cold resume must
verify the saved session and starts with no live callbacks.

Reuse the viewer's question handles. ACP keeps the original property names and values, Codex the question IDs and
labels. Claude needs the original input and answers keyed by unambiguous question text. Keep a live callback by
generation and request ID, the tool ID for the transcript and the agent ID for origin. Codex verifies a child through a
parent spawn. ACP has no equivalent roster here. Claude needs task and run IDs so an old completion can't retire a
resumed child. See `acp/elicitation.rs`, `codex/requests/forms.rs` and `codex/children.rs`.

After journal loss ACP withdraws pending questions and permissions. Codex can repair text and prove some reads from
history but retires old requests too (`acp.rs`, 6055–6079, `codex/recovery.rs` and `codex/requests.rs`, 527). Only the
same live helper could attest that an exact callback still waits. Making it actionable after a gap would require
revisiting R-2G0T3. Keep the omission visible even then.

Codex saves a switch after an accepted start and a matching settings report. ACP checks reported options after each
change, including effort after a model change (`codex/settings.rs`, `acp.rs`, 2746–2870). Keep Claude's requested model,
effort and mode separate from what it reports. A silent tool call can't establish Guarded. The prompt settings proposal
(`prompt-setting-help`, “PR 2”) separates native choices from Farhelm's risk assessment and leaves Claude's choices,
timing and evidence open. This comparison assumes none of that work lands.

## Review of reuse-chat-formatting

[#7180](https://github.com/scode/farhelm/pull/7180/changes)

In an 8,000-entry chat, reusing earlier formatting cut parsing from about 47 MB to 127 KB but used more memory and
showed no repeatable CPU gain. The measurement landed and the app stayed unchanged.

Approved 2026-12-30. No additional work requested.

## Review of copy-unavailable-drafts

[#7178](https://github.com/scode/farhelm/pull/7178/changes)

Session unavailable lets you copy locally held text without sending it. Quit names hidden sessions when it can, and you
still need the host to retrieve files or check uncertain delivery.

Approved 2026-12-30. Keep the offline limits. Pending form answers still require reconnecting. A hidden first message
may escape the Quit warning when launch reports conflict.

## Review of claude-host-proof

[#7184](https://github.com/scode/farhelm/pull/7184/changes),
[#7192](https://github.com/scode/farhelm/pull/7192/changes),
[#7193](https://github.com/scode/farhelm/pull/7193/changes),
[#7194](https://github.com/scode/farhelm/pull/7194/changes),
[#7195](https://github.com/scode/farhelm/pull/7195/changes),
[#7196](https://github.com/scode/farhelm/pull/7196/changes), [#7197](https://github.com/scode/farhelm/pull/7197/changes)

A replacement client recovered a pending request to write a file and denied it once. The study used dummy credentials
and establishes no guarantee about where later prompts go. Direct Claude conversation work is tracked separately.

Approved 2026-12-30. The live question test doesn’t establish recovery after reboot. The December 28 history sequence
still stands.

## Review of prompt-setting-help

[#7177](https://github.com/scode/farhelm/pull/7177/changes),
[#7231](https://github.com/scode/farhelm/pull/7231/changes),
[#7232](https://github.com/scode/farhelm/pull/7232/changes), [#7233](https://github.com/scode/farhelm/pull/7233/changes)

Use Model, Effort and Permissions or type /model, /effort and /permission. A busy Codex session can still accept /clear
when only permission changes are blocked.

Approved 2026-12-30. No additional work requested.

## Review of claude-conversation

[#7241](https://github.com/scode/farhelm/pull/7241/changes),
[#7257](https://github.com/scode/farhelm/pull/7257/changes),
[#7268](https://github.com/scode/farhelm/pull/7268/changes),
[#7275](https://github.com/scode/farhelm/pull/7275/changes),
[#7281](https://github.com/scode/farhelm/pull/7281/changes),
[#7282](https://github.com/scode/farhelm/pull/7282/changes),
[#7284](https://github.com/scode/farhelm/pull/7284/changes),
[#7285](https://github.com/scode/farhelm/pull/7285/changes),
[#7286](https://github.com/scode/farhelm/pull/7286/changes),
[#7287](https://github.com/scode/farhelm/pull/7287/changes),
[#7288](https://github.com/scode/farhelm/pull/7288/changes),
[#7289](https://github.com/scode/farhelm/pull/7289/changes),
[#7291](https://github.com/scode/farhelm/pull/7291/changes),
[#7292](https://github.com/scode/farhelm/pull/7292/changes),
[#7295](https://github.com/scode/farhelm/pull/7295/changes),
[#7313](https://github.com/scode/farhelm/pull/7313/changes),
[#7316](https://github.com/scode/farhelm/pull/7316/changes),
[#7319](https://github.com/scode/farhelm/pull/7319/changes),
[#7323](https://github.com/scode/farhelm/pull/7323/changes),
[#7327](https://github.com/scode/farhelm/pull/7327/changes),
[#7332](https://github.com/scode/farhelm/pull/7332/changes),
[#7335](https://github.com/scode/farhelm/pull/7335/changes),
[#7341](https://github.com/scode/farhelm/pull/7341/changes),
[#7345](https://github.com/scode/farhelm/pull/7345/changes),
[#7348](https://github.com/scode/farhelm/pull/7348/changes),
[#7353](https://github.com/scode/farhelm/pull/7353/changes),
[#7355](https://github.com/scode/farhelm/pull/7355/changes),
[#7356](https://github.com/scode/farhelm/pull/7356/changes),
[#7357](https://github.com/scode/farhelm/pull/7357/changes),
[#7359](https://github.com/scode/farhelm/pull/7359/changes),
[#7360](https://github.com/scode/farhelm/pull/7360/changes),
[#7361](https://github.com/scode/farhelm/pull/7361/changes),
[#7362](https://github.com/scode/farhelm/pull/7362/changes),
[#7366](https://github.com/scode/farhelm/pull/7366/changes),
[#7368](https://github.com/scode/farhelm/pull/7368/changes),
[#7370](https://github.com/scode/farhelm/pull/7370/changes),
[#7378](https://github.com/scode/farhelm/pull/7378/changes),
[#7382](https://github.com/scode/farhelm/pull/7382/changes),
[#7384](https://github.com/scode/farhelm/pull/7384/changes),
[#7386](https://github.com/scode/farhelm/pull/7386/changes),
[#7389](https://github.com/scode/farhelm/pull/7389/changes),
[#7392](https://github.com/scode/farhelm/pull/7392/changes),
[#7394](https://github.com/scode/farhelm/pull/7394/changes),
[#7400](https://github.com/scode/farhelm/pull/7400/changes),
[#7402](https://github.com/scode/farhelm/pull/7402/changes),
[#7405](https://github.com/scode/farhelm/pull/7405/changes),
[#7408](https://github.com/scode/farhelm/pull/7408/changes),
[#7412](https://github.com/scode/farhelm/pull/7412/changes),
[#7414](https://github.com/scode/farhelm/pull/7414/changes),
[#7417](https://github.com/scode/farhelm/pull/7417/changes),
[#7419](https://github.com/scode/farhelm/pull/7419/changes),
[#7420](https://github.com/scode/farhelm/pull/7420/changes),
[#7423](https://github.com/scode/farhelm/pull/7423/changes),
[#7426](https://github.com/scode/farhelm/pull/7426/changes),
[#7429](https://github.com/scode/farhelm/pull/7429/changes),
[#7436](https://github.com/scode/farhelm/pull/7436/changes),
[#7439](https://github.com/scode/farhelm/pull/7439/changes),
[#7441](https://github.com/scode/farhelm/pull/7441/changes),
[#7442](https://github.com/scode/farhelm/pull/7442/changes),
[#7444](https://github.com/scode/farhelm/pull/7444/changes),
[#7445](https://github.com/scode/farhelm/pull/7445/changes),
[#7446](https://github.com/scode/farhelm/pull/7446/changes),
[#7449](https://github.com/scode/farhelm/pull/7449/changes),
[#7451](https://github.com/scode/farhelm/pull/7451/changes),
[#7454](https://github.com/scode/farhelm/pull/7454/changes),
[#7482](https://github.com/scode/farhelm/pull/7482/changes),
[#7483](https://github.com/scode/farhelm/pull/7483/changes), [#7484](https://github.com/scode/farhelm/pull/7484/changes)

Experimental **Claude (Farhelm)** landed for local and SSH Linux x86-64 hosts, with opt-in enablement, separate
folder-trust consent, approvals, multi-select questions, `/clear`, Restart, and recovery across supervisor replacement.

Approved 2026-12-31. Keep the effort open under the existing sequence (text selection next, then shared SQLite
conversation history). Stop/Restart proceeding while a subagent waits for approval is temporarily accepted for Claude
(Farhelm) alongside Codex (Farhelm), and both that follow-up milestone (for Codex and Claude) and macOS session-host
support for Claude (Farhelm) were recorded in [#7522](https://github.com/scode/farhelm/pull/7522/changes). No change to
first-use consent timing while macOS support is pending. The two pre-existing sleeping-host launcher issues surfaced
during review are being planned separately as standalone work (`sleeping-host-yolo-answers`).

## Review of antigravity-restart-history

[#7514](https://github.com/scode/farhelm/pull/7514/changes)

Restart now asks Antigravity to replay earlier messages when Farhelm has no conversation left to show (as after a host
reboot), preserving model and effort, warning on failed or empty replays, and letting a second Restart bypass a hung
load.

Approved 2027-01-01. Leave live verification against installed Antigravity unverified for now (no vendor turns
authorized). Following the council's confident recommendation, make a small direct documentation-only fix updating
`R-N0Z5E` so it covers Antigravity permission cancellations, form cancellations, and unsupported-request errors after a
failed start alongside Codex and Claude. The effort stays open with Conversation history Milestone 1 unscheduled for now
and existing queued plans untouched.

## Review of transcript-text-selection

[#7512](https://github.com/scode/farhelm/pull/7512/changes)

Direct-agent replies, folded commands, and Markdown tables now support character-level selection, word double-click,
paragraph and cell triple-click, and immediate copy-on-release across Antigravity, Codex, and Claude Code.

Approved 2027-01-01. Leave the 4-pixel drag-copy gesture and even sub-glyph hit-testing as landed, and leave edge-drag
auto-scrolling for User experience tweaks prioritization. Following the council's recommendation, make a direct
bookkeeping cleanup removing the resolved whole-line-selection note and narrowing the command-copying note in
`efforts/user-experience-tweaks/`. The effort stays open with Conversation history Milestone 1 unscheduled for now and
existing queued plans untouched.

## Review of codex-child-names

[#7550](https://github.com/scode/farhelm/pull/7550/changes)

Codex (Farhelm) subagent rows above the prompt now show the parent agent's task name (dropping `/root/` and keeping
nested paths) instead of random Codex nicknames, and hovering any Codex or Claude subagent row reveals its full name and
assignment while hiding whenever a permission card or question waits.

Approved 2027-01-01. Leave the effort open as is (`Leave as is`), with nothing new scheduled yet.

## Review of prompt-pickup-status

[#7553](https://github.com/scode/farhelm/pull/7553/changes),
[#7561](https://github.com/scode/farhelm/pull/7561/changes), [#7562](https://github.com/scode/farhelm/pull/7562/changes)

Messages sent to a busy or slow-starting agent now show quiet waiting status lines under the message
(`Waiting for the current step`, `Waiting for the turn to end`, `Not picked up yet` with `Waiting for Claude` replacing
the 1-minute warning, and `Sent, can't confirm pickup` for Antigravity), interrupting Codex before pickup warns and
returns text to Up-arrow recall, and a Claude hook refusal displays its reason inline under the prompt.

Approved 2027-01-01. Following the council's confident recommendation, make a small direct fix replacing "queued" with
"waiting" in both waiting-limit refusal messages (count and size limits) so neither contradicts non-retractable Codex
mid-turn messages, and leave the rare Codex lost-output goal overlap as landed. The effort stays open as is
(`Leave as is`), with nothing new scheduled yet.

## Review of context-after-compact

[#7537](https://github.com/scode/farhelm/pull/7537/changes),
[#7538](https://github.com/scode/farhelm/pull/7538/changes), [#7541](https://github.com/scode/farhelm/pull/7541/changes)

Choosing `/compact` in supported Codex (Farhelm) and Claude (Farhelm) chats now compacts the conversation and refreshes
the context meter with a `~`-marked estimate without an extra model call, while preserving drafts, reconnecting across
network drops, and leaving Antigravity's own command alone until ACP exposes a structured post-compaction count.

Approved 2027-01-01. Following the council's confident recommendations, plan follow-up work in this effort to accept
Codex post-compaction estimates on Codex `0.180.0` and later whenever existing checks pass (instead of exact `0.180.0`)
and to extend and run the local Podman mock-server Claude driver test (`scripts/claude-host-proof/run.py --driver`) with
a `/compact` and context-summary step. Leave the rare Codex Stop-turn overlap as landed. Separately capture a Near-term
TODO to reassess how that opt-in local Claude driver test runs (not known to the maintainer, not run by agents, and not
run automatically in CI). The effort stays open as is (`Leave as is`).

## Review of compact-estimate-followups

[#7590](https://github.com/scode/farhelm/pull/7590/changes), [#7591](https://github.com/scode/farhelm/pull/7591/changes)

`/compact` in a Codex (Farhelm) chat refreshes the context meter on Codex 0.180.0 and every later version. Before, the
exact version check meant that updating to 0.180.1 was enough to make the meter go blank. The local Claude driver test
now also compacts, before and after a `/clear`, against the real Claude program with a stand-in for the model.

Approved 2027-01-02. Nothing was left over. The effort goes on with nothing new scheduled.
