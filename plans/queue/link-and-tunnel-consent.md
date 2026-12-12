# Show the right destination before opening a link

## Start and resume

First check that the nearest Git worktree or jj workspace containing the session (a Git file counts) has a remote for
the Farhelm repository on GitHub. Compare the host, owner and repository to the queue's GitHub project by SSH or HTTPS,
ignoring a trailing `.git`. The planning checkout has root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. If the
remote check fails, write nothing, including the log. Report that the goal needs a Farhelm checkout. Never try an
enclosing checkout. All project paths are relative to this checkout.

Use `plans/AGENTS.md` and the executor reading list. This goal runs in the checkout the executing session runs in, under
the claim protocol in `plans/.agents/executing.md`, steps 1–12. After claim, resolve `log.md` under the directory
printed by `cargo xtask records path plan/link-and-tunnel-consent` per `plans/.agents/outside-files.md`. Invoke
`agent-resumeable` with that absolute log path. If there is prior work, read the entire log, notes and Decisions,
reconcile the record against the working copy and open PRs and complete the step 7 resume check before continuing. No
prior work means a fresh start. Log every consequential choice as DECISION with its reason and alternatives.

## Goal and settled scope

Check the full address, destination preview and click together, including across tab changes.

Execute only the listed headings in `TRIAGE_OUTCOMES.md` under `review_feedback_queue/.agents/execute-outcomes.md`. Read
the matching reports in `review_feedback_queue/`. State the order below before starting. The latest Decisions govern
revisions.

## Stack in execution order

### PR 01 — Check the whole link in formatted text

`trailing-direct-agent-markdown-link-spoofing.md` · Implementation and regression coverage

In a direct agent's reply, one continuous address can open just the first part of the hostname. A file path can also be
cut short. Confirmed. The app renders plain and bold heading text identically but checks links and nearby escapes
separately for each piece. A hover may underline only the prefix. R-NFHM0 describes the split without exempting it from
R-Z6HX9 or R-2VP7A.

Read the whole visible address across formatting changes. Leave ambiguous fragments unclickable.

**Acceptance criteria**

Check the whole displayed row. Link only complete addresses and paths, suppress ambiguous fragments, and test visible
escapes on either side across formatting changes, including tunnel clicks.

**Approach**

Validate visible token boundaries across styled runs before allowing the existing link handler to run.

Map whole visible spans back to styled runs, preserving existing escape rules. Leave ambiguous fragments inert.

Check the following manifest edits against the landed declarations. Include each one where this change touches the
corresponding boundary.

- If changing links.rs tunnel eligibility add open-url-and-tunnels to the grid model implements list.

Start with `crates/gui/farhelm-gui/src/direct_agent/view.rs`, `crates/gui/farhelm-gui/src/direct_agent/links.rs`,
`CONTRACT/direct-agents.md`, `CONTRACT/terminal-links.md`, `CONTRACT/global.md`,
`crates/gui/farhelm-gui/src/direct_agent/transcript.rs`, `crates/gui/farhelm-grid-model/src/paths.rs`,
`crates/gui/farhelm-grid-model/src/links.rs`.

### PR 02 — Confirm which machine a link opens on

`trailing-direct-agent-remote-loopback-opens-undisclosed.md` · Implementation and regression coverage

Before the first tunnel list arrives or after it fails, clicking localhost in a remote agent reply skips the warning.
Even Cmd-click can open the Mac's own port. Confirmed. The transcript loads independently. At mouse down, a missing list
counts like a confirmed local host. A reply before release changes nothing. The failure notice doesn't block clicks.
R-99F5K requires prior disclosure.

Wait until the destination is known. If the check fails, explain why the link can’t open safely.

**Acceptance criteria**

Distinguish unknown from local in transcripts and terminals. Refuse both clicks with an explanation until the
destination is known and any required preview shown.

**Approach**

Gate both link handlers on known destination information and the applicable preview.

Preserve ordinary non-loopback links and program-owned clicks. A missing or unsafe preview cannot turn a tunnel request
into a local open.

Check the following manifest edits against the landed declarations. Include each one where this change touches the
corresponding boundary.

- If changing links.rs tunnel eligibility add open-url-and-tunnels to the grid model implements list.

Start with `crates/gui/farhelm-gui/src/direct_agent/links.rs`, `CONTRACT/direct-agents.md`,
`crates/gui/farhelm-gui/src/terminal/tunnels.rs`, `crates/gui/farhelm-gui/src/terminal/attached.rs`,
`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, `crates/farhelm-helm/src/tunnels.rs`.

### PR 03 — Cancel a link click when switching tabs

`trailing-tunnel-tab-change.md` · Implementation and regression coverage

A drag from a transcript link can open it if you switch to a shell tab by keyboard, move away and back there, then
return to the agent and release with Cmd held. Confirmed in source. The tab switch keeps the press but removes the
movement listener. After repaint, a slight pointer move over the same link restores mouse input. R-NFHM0 and R-Y6G4A
require cancellation.

Cancel the press when you leave the conversation.

**Acceptance criteria**

Cancel pending link presses and drags when hiding the transcript. Test movement and release on another tab so returning
requires a fresh click.

**Approach**

Use existing gesture cancellation on hiding a transcript. Clear the existing press and drag as part of hiding the tab.

Start with `crates/gui/farhelm-gui/src/direct_agent/links.rs`, `crates/gui/farhelm-gui/src/direct_agent/view.rs`,
`CONTRACT/terminal-tabs.md`, `CONTRACT/terminal-links.md`, `crates/gui/farhelm-gui/src/actions.rs`.

### PR 04 — Check the destination of long links

`trailing-tunnel-normalized-length.md` · Implementation and regression coverage

A remote agent's localhost link can fit the 4,096-byte limit as printed but exceed it after the app encodes a non-ASCII
path. Confirmed. The transcript keeps only the encoded address. The tunnel check rejects it, so Cmd-click opens locally.
Shell tabs and the helm check the original bytes. R-EAST9 and R-KJ5VF call for consistent behavior without specifying
which spelling to count.

Use the same length check everywhere. Refuse if the destination can’t be shown safely.

**Acceptance criteria**

Keep the printed address for tunnel checks and requests. Test both sides of the limit and refuse when the required
preview cannot fit.

**Approach**

Preserve the printed address before normalization and apply existing preview limits to it. Keep the destination checks
in the common link path. Apply URL normalization only where the browser needs it.

Preserve ordinary non-loopback links and program-owned clicks. A missing or unsafe preview cannot turn a tunnel request
into a local open.

Measure the printed bytes for tunnel eligibility and show the full serialized destination in the preview.

Check the following manifest edits against the landed declarations. Include each one where this change touches the
corresponding boundary.

- If changing links.rs tunnel eligibility add open-url-and-tunnels to the grid model implements list.

Start with `crates/gui/farhelm-gui/src/direct_agent/links.rs`, `crates/gui/farhelm-grid-model/src/links.rs`,
`crates/gui/farhelm-grid-model/src/paths.rs`, `crates/farhelm-helm/src/tunnels.rs`, `CONTRACT/open-url-and-tunnels.md`,
`CONTRACT/global.md`.

Reuse the work from PR 02.

### PR 05 — Show the destination before accepting a click

`trailing-tunnel-before-presentation.md` · Implementation and regression coverage

With tunnel consent enabled, Cmd-click just as a remote agent link's preview appears can open the page before the Mac
shows its destination. Confirmed in source, timing unmeasured. A modifier event can draw the preview before presenting
it. The press checks only drawing, bounds and coverage. R-YT23K preserves R-99F5K's explicit visibility guard despite
R-5NHH8.

Wait until the preview has appeared before accepting a click.

**Acceptance criteria**

Use the existing presentation signal for each new preview. Refuse early presses even if the preview appears by release.
Test both plain and Cmd-click.

**Approach**

Require the preview's existing presentation acknowledgment at press time. Use the existing presentation check for each
newly displayed destination.

Preserve ordinary non-loopback links and program-owned clicks. A missing or unsafe preview cannot turn a tunnel request
into a local open.

Start with `crates/gui/farhelm-gui/src/direct_agent/links.rs`, `CONTRACT/helm-connection.md`.

Reuse the work from PR 02.

### PR 06 — Keep separate clicks from opening a tunnel

`trailing-tunnel-mixed-gestures.md` · Implementation and regression coverage

Changing Control mid-click on a Mac can leave a transcript link pressed. A later secondary click ending with Cmd on the
same link can open a tunnel. Confirmed in source for those modifier changes. The Mac maps Control-click separately at
press and release. The transcript ignores secondary releases and retains the first press's preview check across another
press. R-99F5K requires one Cmd-click. Native timing untested.

Cancel an unfinished click if another starts or the mouse buttons don’t match.

**Acceptance criteria**

Cancel the old press and drag on mismatched releases or intervening presses. Test translated button pairs and ordinary
clicks.

**Approach**

Clear pending link gestures on an intervening press or mismatched release. Reuse the same gesture cancellation path.

Start with `crates/gui/farhelm-gui/src/direct_agent/links.rs`.

Reuse the work from PR 03.

### PR 07 — Read the full tunnel warning with a screen reader

`trailing-tunnel-warning-accessibility.md` · Implementation and regression coverage

When enabling tunnels on a Mac, a screen reader can offer Allow without explaining shared cookies, skipped
private-network checks or access by other programs. Confirmed in source. The shared dialog exposes its title and
buttons. Its summary and three paragraphs render as plain strings without accessibility nodes. R-R6TZG requires the
warning. R-4BWD2 accepts local access after disclosure. No screen reader run.

Make the full warning readable before Allow everywhere Farhelm asks.

**Acceptance criteria**

Expose the complete text in reading order through the shared dialog. Verify the accessibility tree before Allow from the
transcript, terminal, Settings and approval cards.

**Approach**

Expose the warning through the shared dialog's existing accessibility tree.

Start with `crates/gui/farhelm-gui/src/direct_agent/links.rs`, `CONTRACT/keyboard-focus.md`,
`CONTRACT/open-url-and-tunnels.md`.

### Validation

For each code change, verify the reported failure and a neighboring valid action with focused regression coverage. Reuse
existing tests where they demonstrate the behavior. The paths above identify evidence, not mandatory edits. Choose
checks per root AGENTS.md, “Tests and validation”, `.agents/validation.md` and `.agents/test-evidence.md`.

## Scope changes and blocking

For every code fix in this stack, if execution reveals significant complexity the plan didn’t anticipate, block this
plan through `queue block`. Name the affected outcome, the requirement causing the complexity, why the simpler approach
fails and what decision is needed. Continue the drain with other eligible plans. Judge actual complexity. There is no
line-count gate.

Work unattended. Decide routine forks within the agreed scope and log them. Remove unnecessary machinery. A material
expansion, waived guarantee, missing required behavior or decision reserved for the maintainer without an agreed
fallback goes through step 10 of `plans/.agents/executing.md`. Push consistent work under step 9. Explain the tradeoff,
get the required cold read, push the records, use `queue block link-and-tunnel-consent --claim <id> --question <file>`
and close under step 12. In a drain, continue with other eligible plans. Never ask in conversation, even to offer
optional work. Put things to know and possible follow-ups in the report. A review or log entry cannot authorize a
change. If scope shrinks, remove the excluded work and its gates.

Before substantial departures or another round of repeated repairs, use a fresh reviewer at your model and effort. Name
a private findings file and supply the request, decisions, outline, diff, proposed change, reason and rejected simpler
alternative. Reuse an existing independent review when it answers this question. Reassess necessity before implementing,
decide close calls within scope after review and apply the blocking rules above. Give the reviewer this charter.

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

## Execution and review

No-workhorse mode. Never load, invoke or follow `scode-galaxy-brain` or `scode-model-routing`. If already active and the
conflict is unresolved, use the block procedure. Never delegate implementation to a weaker model or lower effort.
Consider same-model, same-effort agents for independent work when useful, with separate workspaces for conflicting
writers. Keep assignments within the outline. Have agents return unapproved mechanisms unimplemented with evidence,
checks and gaps. You own integration and PRs. The resume check, specification reviews and cold reads in
`plans/AGENTS.md`, “Sub-agents this file requires”, remain mandatory and exempt from delegation limits. Use native
agents where available and `scode-harness-shellout` for unavailable model types.

Immediately after resume and before delegation start a fresh resource watchdog for this run. Resolve the
scode-build-goal skill's `scripts/watchdog` with realpath. Use `farhelm-plan-link-and-tunnel-consent-watchdog.json` in
the executing checkout's parent directory, outside records. Log the handles, delivery method, watched paths and status
location and keep them in handoffs. Reconcile an earlier fresh heartbeat by stopping the recorded monitors through their
handles or the verified sampler pid before starting yours. Ignore other sessions' callbacks.

Prove delivery each session on throwaway status files in scratch using the same mechanism and `--interval 5`. Check for
ALERT with `--synthetic-alert`, exit on killing your test sampler by its status pid, and STALE within two intervals of a
missed sample with observer first and `--stall-after 2`. Stop the trials. For the run use 60 seconds. Start
`watchdog observe --status <file>` before `watchdog sample --status <file>`, passing the sampler a separate `--path` for
checkout root, home, system temp, status directory and scratch. Restart with any additional build directories or
worktrees on other filesystems. Use default alerts for disk below 5 GiB (a quarter on disks smaller than 20 GiB) or
below both 10% and 20 GiB, and memory including cgroups below both 10% and 4 GiB. Expect one alert, another for each
further quarter lost and one on recovery.

In Claude Code use paired 30-minute Monitors. Treat output as notifications, rearm both on expiry or restart, observer
first, and check. An exit is a failure. In interactive Codex use separate `skillette-codex-wake-on-exit` runs with
`--exit-on-event` on the observer. Callbacks arrive at turn ends. Acknowledge observer exit 10 and rearm. On STALE also
stop your sampler by its wake-on-exit handle, inspect its output for missed alerts and restart. Check after arming.
Without working delivery, including noninteractive Codex, log the limitation and use a background sampler with explicit
checks. Never poll on a timer or rely on exit to relay intermediate events.

Run `watchdog check --status <file>` before launches and at natural boundaries including handoffs and after rearming. On
ALERT, WORSE or shortage pause launches, reclaim owned finished workspaces and caches, wait for or halt the responsible
owned work, and resume only on a passing check. Recheck RECOVERED and FRESH. On STALE, ERROR, monitor exit, missing Deno
or failed check pause launches until restored and checked. Stop a hung sampler before replacing it. Log unresolved
shortages or repeated startup or source failures as blockers, defer further retries to the next boundary and use the
executor's inability-to-continue procedure as applicable. Stop your own monitors by their recorded handles on close.

Use `jjstack` for one linear stack on `main@origin`, resuming only this plan’s own open work under step 6. Give each
outcome one commit and one draft PR. Use `plan/link-and-tunnel-consent/<nn>-<short-name>` with the two-digit number
below and base each PR on the preceding bookmark. Restructure corrections in the affected commit, including on resume.
Follow root AGENTS.md for commits, changelog fragments, documentation and validation, and step 8 for the release note.
In each outcome’s own PR remove the finding and its index line, move the outcome to the end of the archive with final
Execution, change ID and bookmark, then amend it with the PR URL. Follow the queue lifecycle. Never edit the plans
directory, mark ready or merge. Before each push verify the claim and push records under step 9.

Require Opus 5.5 at high effort for each PR’s independent review. Start the reviewer with no prior context. Give the
reviewer the checkout root, commit range or bookmark, goal and criteria, a private findings file and this charter.
Review correctness, bugs, missed cases, broken invariants, compliance with acceptance criteria, design fit,
simplifications and idiomatic code. Report most severe first with file, quoted code, problem and smallest fix. Write
only findings and touch no version-control state. Address findings before moving to the next PR. The goal is met when
all drafts are open, every PR has passed review and validation, and the stack delivers all outcomes and satisfies the
latest Decisions. Include the outcome-to-PR mapping in the report. Delivery and close follow under steps 11 and 12.

## Spec compliance

Run `scripts/spec-for` for actual paths and affected parts and read all required material. Run the independent review in
`.agents/spec-compliance-review.md` before each PR’s first push carrying a spec edit and on the whole stack before
delivery under steps 8 and 11. Fix findings and repeat as required. Never deliver on incomplete coverage. Block on any
unlisted change needing approval, quoting the current and proposed rule.

### Must honor

Numbers refer to the PRs above. Apply each requirement to its listed steps, including amendments made earlier in this
stack.

- All · R-BN9KY — Remote messages and agent text are untrusted. Preserve redaction and prevent unauthorized execution or
  secret delivery.
- All · R-569FE — Protect against plausible accidental actions and agent output. Deliberate setup never waives specific
  remote-host safeguards.
- 01, 02, 04 · R-48XTJ — Keep any harness or provider decisions in exhaustive dispatch at the designated owners.
- 01 · R-57YR9 — Recognize complete eligible file paths and exclude scheme-bearing text.
- 01 · R-N67K8 — Retain punctuation, location suffix and session-directory handling.
- 01, 03, 06 · R-M5XPE — Preserve the visible disclosure and unchanged-link checks for file transfer.
- All · R-EAST9 — On Mac, disclose host, port and local plain-click behavior before a remote loopback tunnel gesture,
  keeping any mismatch warning.
- 01, 02, 04, 05 · R-RN9SB — Keep the exact loopback and wildcard host set, with no local host offer.
- All · R-6D18Q — A valid plain click opens directly. Only the embedded helm opens the tunneled URL.
- 01, 02, 04, 05, 06, 07 · R-HHDYN — No host can compromise the helm or another host's security or data.
- All · R-7RVP9 — User-opened tunnels retain the ordinary loopback endpoints and existing supervisor transport.
- All · R-X654M — Do not add a network call to infer or preview a destination.
- All · R-VZT7S — Preserve the native gesture as the user's direct choice.
- 01, 02, 04, 05, 06, 07 · R-KT45S — A supervisor's own authority stops at its host. A remote report alone authorizes no
  wider effect.
- 01 · R-KJ5VF — Equivalent controls on the same target share the operation and pending confirmation across entry
  points.
- 01, 04 · R-NGDBY — Recognize complete web addresses before printed paths over the whole visible line of plain text.
- 01 · R-E1B0S — Preserve conservative delimiters for file paths.
- 01, 04 · R-1A6GH — Keep the 8192 UTF-16 unit logical-line bound separate from URL byte limits.
- 01 · R-2F1VQ — Do not treat a scheme or protocol-relative web token as a path.
- 01, 02, 03, 04, 05, 06 · R-458GX — Keep program hyperlinks limited to HTTP(S) and parsed serialization. Do not
  substitute printed URL text for an OSC 8 target.
- 01, 04 · R-07RYQ — Escape all host-controlled display text and accessible names outside raw PTY output.
- 01, 04 · R-BHA03 — Use the shared host-text rendering and direction isolation, including accessible names and links.
- 01 · R-TVR0D — Escape every agent-controlled value, including warnings, commands, details and accessible text.
- 01, 04 · R-3K9DF — Use only untouched plain stretches for links. Keep escaped editor display separate from raw
  operations and decode a genuine completion only as the exception permits.
- All · R-Z6HX9 — Open exact printed transcript targets only under disclosure and consent rules. Exclude any token
  touching an escape.
- 01, 02, 04, 05 · R-2VP7A — Plain printed addresses need no general hover, retaining the remote loopback exception.
- 01, 03, 06 · R-Y6G4A — Never open on drag, preserving ordinary click jitter.
- All · R-F8C4B — Use the existing owners of focus, layers, questions, work, controls, time and host text.
- All · R-T2TN6 — Verify GUI behavior without manual interaction.
- All · R-T7BJX — For in-process tests flush outside updates and render before querying.
- 01, 04, 05 · R-VE9DD — Use real text layout when testing clipping, wrapping, truncation or grid geometry.
- 01, 04 · R-Q6PFX — Keep the grid model framework-free.
- 01, 04 · R-67S0N — Escape agent values in all visible and accessible text. Insert only escaped command and choice
  names into the editor.
- 01 · R-9AFFA — Retain the transcript's 8192-item and 2 MiB budgets and invalidate changed row and link caches.
- All · R-99F5K — In the Mac app require visible disclosure before either remote loopback click. Only Cmd alone tunnels,
  and failures surface.
- 01, 03, 06 · R-NZ6AQ — Preserve whole-row selection and copying of the exact displayed text.
- 01, 03, 06 · R-PZMVY — Require the same ready file check and painted disclosure from press through release.
- 01, 02, 04, 05 · R-KA8SW — Keep normal web-link hover feedback immediate. Tunnel eligibility is a separate safety
  check.
- 01, 02, 03, 04, 05, 06 · R-E8249 — Refuse an open or transfer when any required display is covered or outside the
  content area.
- 01, 02, 03, 04, 05, 06 · R-5MHWF — Capture cover at mouse down before popovers close and retain refusals through
  release.
- 01, 02, 04, 05 · R-MFT3Y — Show the entire serialized destination. The raw URL remains separately available for tunnel
  checks.
- 01, 02, 03, 04, 05, 06 · R-B9WN9 — Keep the structured editor and protocol behavior confined to direct agents.
- 01, 02, 04, 07 · R-7KPFS — Keep raw host text typed from decode onward.
- 01, 02, 04, 07 · R-V21EK — Isolate each host value from adjacent words.
- 01 · R-6VNWV — Publish only after explicit tunnel consent.
- 01, 03 · R-ZRGPV — Keep the consented raw-TCP relay distinct from SSH forwarding.
- 01, 02, 03, 04, 05, 06 · R-8CCXS — Maintain the refusal for a preview that cannot be shown safely.
- 01, 02, 03, 04, 05, 06 · R-WZMRH — Keep the stream view uncached and self-notifying.
- 01, 03 · R-056D0 — Keep URL and opener diagnostics out of logs. Loopback binding alone protects access.
- 01, 03, 06 · R-7RPY1 — Keep existing disclosure and coverage checks and explain missing disclosure.
- 01 · R-CZFGC — Keep one stream and the session's shared tunnels, veil and notice rules. An inert surface sends
  nothing.
- 02, 03, 04, 05, 06, 07 · R-KJ5VF — Controls for the same target and operation share state and behavior, including any
  pending confirmation.
- 02, 04 · R-0GZCQ — Show actionable failures and keep failed dialogs from appearing successful. Preserve the narrow
  local log-only exception.
- 02, 04, 05 · R-GCBXV — A container is remote even on the helm machine.
- 02, 04, 05, 07 · R-14Z7Z — Keep tunnel failures in a dismissible notice. A refresh cannot erase an open or close
  failure.
- 02, 03, 04, 05, 06, 07 · R-Z0J91 — Keep consent off until accepted and honor revocation.
- 02, 03, 04, 05, 06, 07 · R-6VNWV — Only true consent authorizes a tunnel.
- 02, 04 · R-XVKZJ — Retain the terminal's link handling preference.
- 02, 04, 05 · R-PDTPC — A Tensorlake sandbox is remote for browser links and tunnels.
- 02, 03, 04, 05, 06 · R-WESKB — Retain the terminal's hover and release revalidation on changed unseen evidence.
- 02, 05, 07 · R-R6TZG — Expose all consent, warning and status text to assistive technology.
- 02, 04, 05 · R-7RPY1 — A required disclosure must be fully visible and uncovered, subject to the named display-only
  gap.
- 02, 04, 05 · R-PKRA3 — Keep the existing clipped mouse-blocking hitbox cover test.
- 02, 04, 05 · R-3EVZS — Do not infer extra coverage from a display-only surface.
- 02, 04, 05, 06, 07 · R-ZRGPV — Retain explicit consent for the existing Mac-to-host loopback tunnel.
- 02, 03, 04, 05, 06, 07 · R-DT3YT — Bind the action to the shown target, skip preference and command-determining state
  from its initiating control.
- 02, 04, 05 · R-TS3VJ — Use the existing presentation signal. A newly drawn frame alone cannot establish that a user
  saw an action.
- 02, 03, 04, 05, 06 · R-2TZ5M — Live state may refuse the shown action, never substitute a different one.
- 02, 03, 04, 05, 06, 07 · R-CZFGC — Keep one stream per surface and shared session tunnels. An inert surface sends
  nothing.
- 02, 03, 04, 05, 06 · R-NFHM0 — Use drawn layout, unchanged targets, complete unescaped text and the shared file and
  tunnel gestures. Cancel dragged or inert presses.
- 02, 04 · R-ESYF1 — A terminal link press must match the current and painted grid cell.
- 02, 07 · R-BHA03 — Escape and isolate all host text through one element.
- 02 · R-3K9DF — Use plain stretches for actions, raw values for identity and escaped text for display.
- 02 · R-67S0N — Display host text escaped including accessibility, command names, warnings and tool details.
- 02, 04, 05, 06, 07 · R-056D0 — Keep tunnel URLs out of logs and retain the loopback trust boundary.
- 02, 07 · R-07RYQ — Escape hidden and direction controls across non-terminal display and accessibility surfaces.
- 02, 04, 05 · R-Y6G4A — No drag opens anything. Ordinary small jitter can still be a click.
- 02, 04, 05 · R-NM54E — Explain shared loopback origin, cookies and private network consequences.
- 02, 04, 05 · R-4BWD2 — Explain the listener’s lack of authentication.
- 03 · R-K1MAG — Switching tabs preserves distinct transcript and shell surfaces.
- 03 · R-T9ZRX — Preserve tab chord focus and reveal behavior.
- 03 · R-GB343 — The direct-agent main view and ordinary terminal tabs remain separate.
- 03 · R-RXT95 — Keep mounting and reachability keyed to the current session and connection. A hidden queue cannot make
  an inert pane active.
- 03, 05 · R-HSMRA — Use a fake ordered channel and executor time with deterministic GPUI scheduling.
- 03, 06, 07 · R-RN9SB — Use the listed loopback address set. A local host gets no offer.
- 03, 06 · R-2VP7A — Ordinary complete printed URLs need no disclosure except the remote loopback hint.
- 04 · R-CBPTF — Only the tunnel host and port replace the original URL components.
- 04, 07 · R-N9C6S — Use HostSentence for host values embedded in app wording.
- 04, 05 · R-95RYK — Use escaped accessible text in hover help.
- 04 · R-R6TZG — Expose consent, status and warning words to assistive technology.
- 04 · R-VNDSJ — Leave the separate agent open-url admission rule intact.
- 04 · R-5Q2Z8 — Preserve raw validation before parsing and the complete original value on cards.
- 05 · R-G9KB0 — Use the shown target, consent and preconditions, or ignore the gesture, subject to named exceptions.
- 05 · R-5NHH8 — Sub-second early input may act as delivered except where a specific guard applies. Preserve specific
  protections.
- 05 · R-YT23K — Enforce named guards even against early input.
- 05 · R-0GZCQ — Surface actionable refusals and failures. Keep narrow log-only exceptions and distinguish a completed
  mutation from a later failure.
- 07 · R-NM54E — Explain shared cookies and lack of private-network checks for pages served from Mac loopback.
- 07 · R-4BWD2 — Disclose access by any local program to the unauthenticated listener.
- 07 · R-Q7TQ3 — The approval card uses the same warning and consent, without granting any broader permission.
- 07 · R-6D9A7 — Keep this option specific to the Mac app.
- 07 · R-W4PPP — Preserve keyboard scrolling of long permission details, warnings and menu choices.
- 07 · R-A06TZ — Give scrollable nonfocusable content a named keyboard stop.
- 07 · R-1Q5TH — Keep independent approvals reachable while the page behind a modal is inert, subject to the named gap.
- 07 · R-4PRNS — All openers use the same raised tunnel warning above approval cards.
- 07 · R-JTDP4 — The warning veil stays below approval cards.
- 07 · R-9CBSD — Test focus-listener reactions in an activated in-process window.
- 07 · R-CYFE7 — Freeze a confirmation's targets, consequences and conditions with its displayed value, preserving
  existing exceptions.
- 07 · R-CJBKS — Hold a consent save's action claim until it finishes and decline an open from a retired source.
- 07 · R-GN61V — Keep the shared warning and actions reachable within the dialog.
- 07 · R-NJES0 — Retain accessible labels and roles.
- 07 · R-67S0N — Keep agent text escaped up to and including prompt editing and accessible names.
- 07 · R-3K9DF — Separate escaped display from raw values or plain stretches used for actions.
- 07 · R-TRNS6 — Use escaped host sentences for host values in the title.

### Must change

Apply each edit in the indicated outcome’s PR. Keep summaries and details accurate. The quotations identify the affected
cases at planning time. Preserve unrelated requirements and all earlier additions when another step touches the same
rule.

#### PR 01 · R-NFHM0 in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`

Current wording at planning

> each host part of a row's sentence offers what `farhelm_grid_model::text_links` finds in its drawn spelling, kept only
> where the stretch neither contains nor touches an escape (`HostText::plain_stretches`)

Planned wording for this case

> recognize complete addresses and paths in the row's displayed host text across style boundaries, keeping only
> unambiguous tokens that neither contain nor touch an escape in the whole row

### Concern checks

- All · R-3BX7G — No. The plan adds no supervisor wire requirement.
- All · R-6D400 — No change to host adoption, client tags, snapshots or replay.
- All · R-ZM4W8 — No new persistence, changed default or on-disk meaning. Transient state remains transient.
- All · R-QMPWJ — No earlier launch needs a retired path or a changed input.
- All · R-RDJKN — No. Release-site and feedback requests stay unchanged.
- All · R-C5698 — No install, update, bundle or published layout changes.
- All · No change to taught CLI commands or terminal input and output. Existing command and terminal contracts still
  apply.
- All · No new outbound service, credential flow, trust decision or destructive action. Keep existing authority limited
  to the intended target under the security and agent integration contracts.
- All · No new harness or provider branch in shared code. Keep existing exhaustive dispatch under root AGENTS.md, “Code
  rules”.

## Release note

No release note needed.
