# Open Markdown web links from the label in the Farhelm interface

## Goal and settled behavior

In a remote Codex session the maintainer had to expand “Open the TODO planning picker”, find the address and then
Cmd-click it. The Farhelm interface already has both strings. Let the user point at the label, check the destination and
Cmd-click there. Keep the reply compact. Apply this equally to Antigravity and Codex, without special treatment for
pickers, instructions to the model or changes to the wire, terminal interface or tunnel service.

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

The maintainer chose “Only the link clicked”, “Allow explicit Copy link with a warning that the full URL isn't visible”,
“cancel in that case” for a changed route, “showing the destination in the menu is enough” and “Carry out my choice as
soon as the menu appears” for early Enter. Keep those decisions. The examples use synthetic destinations.

## Proposed implementation

No dependency on another queued plan. This extends the existing Markdown renderer and shared link checks. No new
provider dependencies, prompt instructions, model calls, summaries or persistent state. Neither
[Codex app-server](https://developers.openai.com/codex/app-server/) nor Antigravity needs a version or mode change. A
future [Claude Agent SDK](https://code.claude.com/docs/en/agent-sdk/typescript) integration gets the same behavior when
it supplies ordinary Markdown replies. Leave provider integration and approval cards alone.

Build this desktop change in two ordered, independently testable PRs. Neither depends on the prompt strip. Include the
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

Prefer extending `geometry::RowIdentity::of` with cell and original span for both reveal and menu, without a new
transcript index. Keep stricter drawn geometry checks for a press. Factor admission to take an explicit action, with the
existing modifier conversion for clicks. A request to tunnel must fail if the route disappears.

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

Reuse `DisclosureView::panel` content and `prompt::when_shown` to check presentation of the entire menu. Highlighting an
item cannot establish that the address appeared. Keep at most one pending activation for that menu. Avoid a general key
replay queue or changes to unrelated menus.

## Evidence for delivery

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

In PR 1 cover recognition, disclosure, early reveal and routing. In PR 2 cover the menu, exercise both paths together
and remove only the linked TODO. Leave the brief, Status, direction, existing decisions, review section and any new
TODOs to plan review. Reassess the effort in the delivery report with lessons and a recommendation on how much to take
on next or whether to stop. Leave website docs and docs shots alone.

## Running unattended

First verify the nearest Git worktree or jj workspace containing the working directory (a Git file counts) has a remote
for github.com/scode/farhelm over HTTPS or SSH, optional .git suffix. If not, stop before writing anything, including a
log. Never try an enclosing checkout. Paths are relative to the checkout the executing session runs in.

Follow `plans/.agents/executing.md`, “Executing one plan”, including its claim and resume checks. After claim, resolve
the absolute path of log.md in the directory from `cargo xtask records path plan/direct-agent-web-labels` per
`plans/.agents/outside-files.md`. Invoke agent-resumeable there immediately after checkout verification. If it exists,
read it all and reconcile the latest Decisions, actual checkout and GitHub PRs before resuming. Otherwise start fresh.
Keep notes in the record. Log significant choices and alternatives as DECISION as they happen.

Use no-workhorse mode. Never load, follow or invoke scode-galaxy-brain or scode-model-routing. Consider parallel
delegation at your own model and effort for speed, never cheaper or lower effort. Use separate workspaces for
conflicting work. You own integration and the stack. Exempt the resume check, block and report cold reads, spec and
wording reviews required by `plans/AGENTS.md`, “Sub-agents this file requires”, and the independent reviews below. Use
native agents where available and scode-harness-shellout otherwise.

### Resource watchdog

Immediately after resume setup and before delegation run the installed scode-build-goal skill's scripts/watchdog
(resolve with realpath). Follow “Resource watchdog” there for verification, thresholds, delivery and recovery. Use
farhelm-plan-direct-agent-web-labels-watchdog.json in the executing checkout's parent, outside the record. Watch the
checkout, home, system temp, status directory and session scratch with --path every 60 seconds. Add new filesystems for
builds or workspaces by restarting. Keep default thresholds. Log handles, paths and delivery in every handoff. Reconcile
and stop previous owned monitors before starting your own. Ignore unrelated callbacks.

Prove alert, killed sampler and stale heartbeat delivery with separate five-second throwaway runs per skill. Arm observe
before sample, then check. Claude Code uses paired maximum-duration Monitors rearmed together. Interactive Codex uses
skillette-codex-wake-on-exit for both, observe with --exit-on-event. Acknowledge and rearm events, replace a stalled
sampler after checking its output. If verification fails or callbacks are unavailable, log why and run sample in the
background. Check before each workload launch and at natural boundaries, never poll. Pause launches on shortage or
monitoring failure until check passes. Reclaim only owned finished resources, stop responsible owned work if necessary,
restore monitoring without duplicate writers. Log and block on persistent failure, missing Deno or unresolved shortage.
Stop owned monitors on close.

### Stack and review

Use jjstack for a linear stack of small draft PRs with bookmarks `plan/direct-agent-web-labels/<nn>-<short-name>`. Start
from main@origin or resume only this plan's own open stack per step 6. Stay on that base. Apply step 9 before every
push. Restructure corrections into their owning PRs including resumed work. Never mark ready, merge or edit plans/.
Follow root AGENTS.md for commit conventions, changelog fragments, tests, documentation and validation.

Before finishing each PR require one independent fresh-context **Opus High** reviewer. Supply the checkout root, range
or bookmark, goal, applicable instructions including the full test checklist when relevant, and a private findings path.
Review correctness, bugs, edge cases, invariants and acceptance criteria, design fit, simpler options and idiomatic
code. Report most severe first with file, quoted code, problem and smallest fix. Edit nothing else and touch no VCS
state. Resolve findings before moving on.

Before a substantial departure or another round of repeated repairs, reassess necessity with a fresh reviewer at your
own model and effort. Reuse a suitable checkpoint. Supply request, decisions, outline, current diff, proposed departure,
reason and simpler alternative ruled out. Bound delegates to the approved scope. Have them report unimplemented
dependencies, checks and gaps at handoff. Give the reviewer this charter.

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Never ask in conversation, even optionally. Decide and log routine forks including in-scope reuse choices. Remove
needless machinery while preserving guarantees. For unauthorized expansion, weakened or omitted behavior or any missing
required approval, continue independent work then block per step 10 with the concrete tradeoff. A log or review cannot
authorize it. Put observations and possible follow-ups in the report. Done when the open draft stack meets the goal and
latest Decisions and each PR passed review. Delivery is a separate closing step.

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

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

### Must change

Apply the following edits in the named PRs, keeping other clauses. The maintainer explicitly confirmed the gestures,
disclosures and copy behavior. The layer and implementation rules follow from those choices.

1. CONTRACT/direct-agents.md R-Z6HX9. Replace “A shortened path or differing label only toggles the full line” and
   detail “When the label differs ... Each such target appears after its label” for PR 1. “Only a qualifying Markdown
   web label (eligibility in R-NFHM0) opens its destination directly after full hover disclosure (R-99F5K). A valid
   early click or one whose panel cannot fit reveals just that occurrence's address and never opens it. Other differing
   labels and shortened paths retain the line or drawer toggle, which leaves qualifying labels alone.” Scope “a click on
   a cut-off label still closes an open one” to toggle labels. PR 2 add “Right-click offers the same disclosure and
   eligible routes in a menu. Only Copy link copies the serialized URL independently of visible row text, including with
   a visible warning when the destination cannot fit.” Keep existing ordinary copy rules.
2. direct_agent/CONTRACT.md R-99F5K. Current “remote loopback links ... require the remote-host hover ... at press”,
   “any other click opens ... on this Mac.” PR 1 “On every platform a qualifying web label requires full, presented,
   uncovered disclosure of its browser destination and applicable warnings at press to open. Keep the same occurrence,
   route and disclosure through release. Preserve the Mac loopback checks and failure notice. An early or oversized
   reveal under R-Z6HX9 opens nothing.” PR 2 “A separate menu command may use the menu's own presented disclosure
   instead. Offer navigation only when the route is known and shown. A copy-only menu gains no later command.” Preserve
   consent and refusal details, including no fallback.
3. direct_agent/INTERNALS.md R-NFHM0. Replace “a label that differs ... reveal the line”, “Other web addresses have no
   display” and primary-only scope. PR 1 “Except for differing web labels matching one entire strict printed HTTP(S)
   destination in the original bounded row, keep existing toggle and printed rules. Require the unshortened,
   unambiguous, escape-free label and target, with cell boundaries and visible painted hits respected. Only a first
   undisturbed primary click on the same occurrence acts under R-99F5K. A reveal is per occurrence, separate from line
   folds. A changed target, route, cover or stale geometry cannot authorize an open.” PR 2 “Right press opens only that
   occurrence's menu. Require a separate visible command press or ordered key activation once its first valid frame is
   shown. Cancel pending activation on dismissal or invalidation. Recheck the occurrence and presentation before copying
   or opening. When only the warning and Copy fit, require both visible and uncovered and expose the destination
   accessibly. Otherwise offer nothing if those cannot fit.”
4. layers/CONTRACT.md R-MRDFC. PR 2 replace “anchored to their row's button” and “The one menu ...” with “Pointer menus
   stay at their opening point, anchored to the row's ⋯ button for sidebar menus and to the live link occurrence for a
   transcript web menu.”
5. layers/CONTRACT.md R-7W585. PR 2 detail “The session, group, marked-session and host menus opt in” becomes “The
   session, group, marked-session, host and transcript web link menus opt in”. Generic summary remains true. Ordinary
   reset and deliberate close stay unchanged.

6. R-47Y29 currently requires “clicks and Cmd-clicks are refused with an explanation” pending locality and “either click
   also needs the remote-host hover” for remote sessions. In PR 1 replace “clicks and Cmd-clicks are refused with an
   explanation” with “clicks and Cmd-clicks cannot open the link and must explain why, even when an early click on a
   qualifying transcript label also reveals its address (R-Z6HX9)”. In detail start the second paragraph with “An early
   click on a qualifying transcript label under R-Z6HX9 only reveals its address. Keep the refusal explanation even
   then, including while locality is unknown.” Keep remaining detail, Linux gap and existing enforcement.

PR 2 append to the Mac portion of that summary “A transcript label menu can supply the same full, uncovered disclosure
itself. Opening still requires known locality and unchanged disclosure. A separate press needs it at press through
activation, and ordered Enter can act once on first presentation (R-G9FHQ).” In detail after “sends the helm nothing.”
insert “For a qualifying transcript label, the menu may present the same disclosure without prior hover. Its navigation
choices require locality known when the menu opens. A pointer choice needs a new press on a shown command and unchanged
disclosure through release. An early Enter selects in input order and acts once when the menu first presents the
required information fully visible and uncovered. Never wait for a locality reply to make a choice available. Dismissal,
replacement or invalidation cancels pending activation.” Keep the no-fallback refusal. Add enforcing references to
actual early-reveal and early-menu tests as each lands. Record the dated decision in spec-lore/HISTORY.md citing R-47Y29
and R-Z6HX9 with the supplied decision as source, preserving earlier entries. No rule retired.

Keep the existing explanation with a Mac refusal even if the label also reveals its address. R-SZ05K continues to govern
opening. A reveal alone never passes admission.

Record dated confirmation in spec-lore/HISTORY.md and the direct_agent and layers histories under those IDs. The
December 21 label choice is superseded only for these web labels, and December 26's menu list now includes this menu.
Keep December 22's Mac and presentation protections.

### Must honor

- R-SMCM7, R-F64VS, R-4DGJ9 record and reconcile confirmed decisions.
- R-48XTJ, R-K9N6P keep shared harness behavior and provider interfaces.
- R-5B6V2, R-F20D9, R-CZFGC bind reveals to current replies, retire replaced content and abandon parked presses.
- R-N40W8, R-P8XKC keep menu keys out of chat and retain permission and form guards.
- R-3K9DF, R-Q52B9, R-XJGTX preserve original plain stretches and transcript sizing.
- R-B73XR, R-FV5SS, R-GZTRS keep the editor context menu disabled and preserve refusal placement and stacking.
- R-0Y33Y, R-11XY6 preserve guarded interaction reporting.
- R-KA8SW, R-WZMRH underline immediately and keep the transcript outside the store cache.
- R-GTEKC, R-8GH0R keep focus tracking in the coordinator.
- R-KT45S, R-569FE, R-BN9KY, R-CZJE4, R-S4PS3 keep untrusted data and host authority separate.
- R-KJ5VF, R-0GZCQ share state and surface failures under existing exceptions.
- R-7RVP9, R-X654M, R-APDH7 keep network paths unchanged.
- R-G77EW, R-XVKZJ preserve terminal behavior.
- R-SD8RV, R-G048R use the display name only for display.
- R-C8037, R-2K9Y4 bind full session identity.
- R-NGDBY, R-2F1VQ, R-1A6GH, R-D3RVW, R-458GX keep whole strict addresses, budgets and separate tunnel admission.
- R-53NPC, R-WESKB, R-6JPXJ, R-QFVNG, R-B0RDQ keep bounded warning and mismatch rules.
- R-K8Q84, R-BT6PW, R-PQ8AW, R-XZPGE, R-F5PSM reuse the scanner and preserve OSC evidence.
- R-V3N05, R-6D18Q, R-EAST9, R-RN9SB, R-QR62Q keep opener, loopback and permission boundaries.
- R-NM54E, R-Z0J91, R-6D9A7, R-6VNWV preserve Mac consent.
- R-CBPTF, R-C5RDQ, R-0FQEB, R-14Z7Z keep tunnel rewrite, lifecycle, confinement and failure notice.
- R-VZT7S, R-GR4N4, R-056D0 keep user selection separate from agent approval and omit sensitive logs.

- CONTRACT/direct-agents.md R-Z6HX9, R-PW8TS, R-TVR0D, R-Z2PG9 Keep labels compact, announce the target once and remove
  withdrawn text everywhere.
- direct_agent/CONTRACT.md R-99F5K, R-67S0N and CONTRACT/security.md R-07RYQ Isolate untrusted text and check the
  destination before opening.
- direct_agent/INTERNALS.md R-NFHM0, R-W4Y0S, R-9AFFA, R-Q76YA, R-NZ6AQ, R-7Q1B1 Preserve folds, selection, ordinary
  copy and the scroll anchor.
- terminal/CONTRACT.md R-SZ05K, R-8CCXS, R-GJ3JZ and terminal/INTERNALS.md R-5MHWF, R-E8249, R-G4KWT, R-MFT3Y, R-H10EB,
  R-M0ZGB Share admission and require a presented, uncovered disclosure before opening.
- CONTRACT/terminal-links.md R-VSRPH, R-MMYJW, R-Y6G4A, R-2VP7A, R-7RPY1, R-5V0FF, R-EFMN6, R-GVP2M, R-NR8DB, R-1A5SK,
  R-4880G, R-FGVP1, R-S42ZX, R-38NZE, R-ZS6G6, R-7ED6A, R-6KVKF Keep terminal recognition, warning evidence, length
  limits and disclosure placement intact.
- CONTRACT/file-links.md R-F53V8, R-M5XPE, R-1JGRX, CONTRACT/terminal-links.md R-3FK26 and components/CONTRACT.md
  R-KB6F9 Keep file handling independent and respect the order of clipboard writes.
- layers/CONTRACT.md R-MRDFC and R-7W585, R-SH3DN, R-D2GV0, R-3G09N, R-YXHDK, R-RWZ0K, R-PKRA3, R-B0G0D, R-2B4KQ,
  R-RC5MA, R-X7RG1, R-9B0KF, R-4PRNS, R-35JH4 Anchor the menu to the live link and use guarded dismissal on loss.
- CONTRACT/keyboard-focus.md R-R6TZG, R-RXA7R, R-1AA63, R-GF2M4, R-6V6DF, R-4PAGG, R-9K1CK, R-REG31, R-DK175, R-KR9GC,
  R-2805S, R-ZQ9X6, R-2J825, R-9GM3R, R-G9FHQ Preserve keyboard order, outside-click handling and focus return.
- focus/CONTRACT.md R-J71VR, R-XBPQ5, R-HS3P1, R-MGT79, R-RW94D and focus/INTERNALS.md R-B6QNX Use normal menu priority
  and the existing automatic close guard.
- prompt/CONTRACT.md R-TS3VJ, R-45WFZ, approvals/INTERNALS.md R-CJBKS, CONTRACT/helm-connection.md R-G9KB0, R-5NHH8,
  R-YT23K, R-P2EH0 Do not carry a pending menu choice into a prompt or consent dialog.
- components/CONTRACT.md R-7KPFS, R-BHA03, R-V21EK, R-N9C6S, R-95RYK, R-NJES0, R-ZXHK1 and
  CONTRACT/desktop-chrome-and-ui.md R-4J7VJ, R-04M12 Fit commands, warnings and the full destination together before
  offering navigation.
- CONTRACT/session-identity.md R-B37QE and store/CONTRACT.md R-J76YW Drop stale actions when the session changes.
- crates/gui/INTERNALS.md R-1CA9Z, R-T2TN6, R-4K6V3, R-8MRC4, R-G645K and crates/gui/farhelm-gui/INTERNALS.md R-F8C4B,
  R-6A4K7, R-N05K3, R-RQX27, R-T7BJX, R-VE9DD, R-HSMRA, R-9CBSD Test the actual rendered hit with controlled platform
  and browser dependencies.

### Concern checks

No wire or fixture changes (R-3BX7G), host adoption or replay changes (R-6D400), site changes (R-RDJKN), persistent
changes or new defaults (R-ZM4W8), earlier session incompatibilities (R-QMPWJ) or packaging and release changes
(R-C5698). No CLI, PTY, provider branch, credentials or destructive action. Yes to a user trust decision on an untrusted
label. See CONTRACT/global.md, CONTRACT/security.md, CONTRACT/terminal-links.md and CONTRACT/open-url-and-tunnels.md.
Only an explicit gesture can open or copy. Same network inventory.

Run the whole-stack review once under `plans/.agents/executing.md`, “Executing one plan”, step 11, then its wording
review. Apply `.agents/spec-compliance-review.md`, “Repeating a review”. Verified local text and spec corrections do not
restart ordinary review, scope reassessment or unaffected tests. Block for any unlisted change requiring the maintainer.

## Release note

No release note needed.
