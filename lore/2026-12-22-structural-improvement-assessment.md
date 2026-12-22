# Structural improvement assessment, 2026-12-22

NOTE: This is a list of proposals, not a list of decisions. Nothing here has been started or approved. It covers the
product code and its tests at `649b5362b`, not the maintainer tooling.

NOTE: Everything here comes from reading source, specs, git history and the review queue. Nothing was built, run or
reproduced. Sizes are guesses.

## The question

Which changes would prevent real classes of bugs, at a cost the evidence justifies? The bar was a history of bugs or a
concrete live risk, plus a tractable fix: a type, a safe default, one owner, an exhaustive match or a testable seam.
Style didn't count.

## How the list was made

I started from the 545 `fix:` commits since 2026-11-20, the open findings in `review_feedback_queue/`, three code
surveys (supervisor, helm, tests) and direct reading. That gave 17 candidates. An Opus agent at high effort and a
`gpt-6.3-astra` agent at medium effort reviewed them independently, then both got a second round on the points where
they disagreed. I checked the claims that decided an item's place in the code.

The reviews mostly made things smaller. Several candidates named a real bug but proposed an abstraction much larger than
the evidence supported. Many history citations didn't survive reading the commit message, so the lists below are much
shorter than the ones I started with. The queue is source analysis too, some of it is stale, and its "highest" bucket is
also the default when a reviewer is unsure, so a queue entry alone wasn't treated as proof.

Path prefixes: SUP = `crates/farhelm-supervisor/src`, HELM = `crates/farhelm-helm/src`, GUI =
`crates/gui/farhelm-gui/src`. Queue files are named without the `trailing-` prefix and `.md` suffix.

## The list at a glance

| # | Improvement | Kind | Size | Opus | Astra |
|---:|---|---|---|---:|---:|
| 1 | Old agent credentials are always cleared when they should be | Live security bug | S | 1 | 1 |
| 2 | Lost tool details make a permission request fail closed | Live consent risk | M | 2 | 2 |
| 3 | Confirmation dialogs wait until shown, by default | Unsafe default | S-M | 3 | 3 |
| 4 | Bulk Replace decides a deletion from one reading | Torn state | M | 4 | 4 |
| 5 | Screen readers speak label text, by default and tested | Unsafe default, blind test | S | 6 | 8 |
| 6 | The environment approval card shows what it authorizes | Consent gap | S-M | 7 | 7 |
| 7 | Cleanup keeps the identity of the host process it adopted | Lost state | M | 13 | 6 |
| 8 | A new host state can't be silently allowed | Compiler enforcement | S | 10 | 11 |
| 9 | Farhelm's own Codex arguments survive a `--` | Live bug | S | 8 | 13 |
| 10 | Bulk Stop and suspend rechecks the original selection | Live bug | S | 5 | 12 |
| 11-15 | Small fixes: Trash, voice, links, Restart with, import | Point fixes | S each | 9-15 | 5-15 |

Only 2, 3, 4, 5, 7 and 8 are structural. The rest are bugs with small fixes that the review confirmed in code. I'd
rather say that than dress them up as refactors.

## The items

### 1. Old agent credentials are always cleared when they should be

**Problem.** When the helm delivers agent credentials to a host, it first removes settings left by older versions. If
that cleanup fails, it withholds the new credentials and sets the desired stamp to `None`. `None` also means "I don't
know what the host has". If the record is already `None`, the two compare equal and the helm skips the write that would
have replaced the old credentials with the reduced set. HELM/provisioning/credential_delivery.rs, the comparison after
`retire_legacy_settings` (about line 2267).

**Change.** Write whenever something was withheld (`|| withheld`), with tests for unknown, withheld and both agents. A
`Delivered { Unknown, Known }` type was considered. Both reviewers thought it was more than one comparison needs.

**Keep.** The early return for a Codex entry that setup can't resolve, and not clearing anything after a failed lookup
(R-NKVFJ, #4751). Rules: R-5QXB1, R-VRQS8.

**Evidence.** #5339; queue `claude-legacy-cleanup-skips-agent-credentials`.

### 2. Lost tool details make a permission request fail closed

**Problem.** With directly integrated agents, Farhelm shows a permission request using what the agent reported earlier
about that tool call. Reports can be lost: a gap in the stream, a message too long to keep, a malformed update, an evicted
record. Most of those paths leave no mark, so a later request can show an old or empty description of the command or edit
the user is about to allow. SUP/direct_agent/acp.rs: `on_gap`, `on_dropped`, `parse`, `body_part`, `remember_call`,
`update_tool`, and `on_request`, which treats a call it has no record of as new.

**Change.**

- A loss with a readable call ID sets that call's action to unknown. The existing path already cancels a request for a
  running call with an unknown action. A complete later report restores it.
- A loss that can't be tied to a call (a gap, a dropped message that may have been a tool message, a malformed tool
  message with no ID, eviction of a *running* call) clears every running call's action and sets one saved "starts may be
  missing" flag. While it is set, requests naming an unknown call are cancelled.
- The flag clears when the agent really answers the turn, on a new conversation or process, and when a replay finishes.
  It must not clear when a turn is superseded or locally cancelled, since the agent may still be working.
- A malformed edit body reads as unknown, not as an empty replacement.

**Keep.** Requests before their tool start stay allowed when nothing was lost (R-5B6V2). A dropped message must not
withdraw requests already shown or be routed through gap recovery (#5616). R-2G0T3 says a dropped message gets only a
warning, so it needs an amendment.

**Cost.** Some legitimate requests will be refused while the flag is set. How many depends on how often agents ask before
reporting the tool start, which nobody has measured. Measure that first.

**Evidence.** #5367, #5426; queue `acp-gap-keeps-stale-tool-actions`, `acp-malformed-tool-call-dropped`,
`acp-max-open-tools-eviction-forgets-action`, `acp-diff-coerces-malformed-text`.

### 3. Confirmation dialogs wait until shown, by default

**Problem.** GPUI redraws a changed window before it handles a key (`vendor/gpui-pre/src/window.rs`, about line 6510).
An Enter meant for the old screen can therefore land on a dialog the user has never seen. Dialogs have a guard for this,
but it is off by default (GUI/prompt.rs, `wait_until_shown`) and two product questions turn it on. After a refused
attempt the dialog also accepts another answer before the reason has been shown.

**Change.** Turn the guard on by default with a named opt-out, and re-arm it after a refusal. Cancel stays immediate.

**Keep.** Early input is accepted in general (R-5NHH8). R-XRNS6 makes destructive confirmations the exception. Applying
this to harmless questions goes further than the spec asks, which is fine but should be said in the PR.

**Dropped from this item.** A general "consequential button" type, one owner for every view's shown-action state, and
gating every checkbox. Consent switches already have a guarded constructor (GUI/settings/configured.rs,
`consent_switch`); check that switches granting standing consent, such as creating sandboxes without asking, use it.

**Evidence.** Both reviewers read and accepted #4812, #4849, #5007, #5050, #5205, #5324, #5328 and #5337 as the same
class. To be fair about it: most of those were in menus, the launcher and switches, so they show the class recurs, not
that this default would have stopped them. The live dialog cases are in the queue: `plain-replace-yolo-missing-presentation-wait`,
`async-stop-suspend-prompt-unpresented-confirm`, `async-bulk-env-prompt-unpresented-confirm`.

### 4. Bulk Replace decides a deletion from one reading

**Problem.** Before bulk Replace deletes a direct-agent session, it checks whether the conversation could be lost. It
reads the carried run, the status and the listing separately (SUP/service/core.rs, `check_bulk_replace`), so the three
can describe different moments. Separately, when a host goes away its conversation state is dropped in one step and the
link marked in another, and unsaved model and effort choices and the tail of the agent's error output go with it
(SUP/direct_agent/runtime.rs, `drop_core_and_viewers`, `set_link`).

**Change.** `close_if` in the same file already builds one reading under one lock. Extend that reading and use it here,
then retire the state and the link in one operation that keeps the choices and the error output. A full
`Serving | Retired | Empty` state machine isn't needed.

**Keep.** The transcript is dropped on purpose (R-KTME5, R-BQ832). One reading still leaves a gap before teardown closes
the runtime, so the close must recheck.

**Evidence.** #5627 fits directly; #5545 and #5547 are consequences. Queue `bulk-replace-direct-agent-split-lock`,
`carried-run-link-gone-window`, `drop-core-discards-config-overrides`, `drop-core-discards-stderr-tail`.

### 5. Screen readers speak label text, by default and tested

**Problem.** For a plain label, the accessibility layer speaks its *value*. Our vendored GPUI copies `aria_label` only to
the *name*, so a label is silent unless its author also sets a value, and almost none of the roughly 88 label sites do.
The test helper reads the name, so silent labels pass (`vendor/gpui-pre/src/elements/div.rs`, `write_a11y_info`;
GUI/test_support.rs, `label`). #5648 set out to fix one of these and the label still has no value.

**Change.** Use the label text as the value when a label has none, and make the helper read what is spoken. About ten
lines in the vendored code, through its patch file (`vendor/README.md`). Name checks stay for buttons and inputs.

**Not verified.** Astra confirmed this against the Linux accessibility bridge's source. Nobody has listened to VoiceOver.

**Evidence.** #5001, #5486, #5648; seven or so queue entries ending in `missing-aria-value` or `missing-live-value`.

### 6. The environment approval card shows what it authorizes

**Problem.** When an agent asks to create a cloud sandbox, Allow also covers its size and, if needed, building and
preparing a billed snapshot. The helm has that scope and uses it to dispatch, but the card doesn't show it
(HELM/agent_requests.rs, about 4845-4942; `crates/farhelm-proto/src/approvals.rs`, about 256).

**Change.** Carry the same scope on the card and show it. R-GHTWC describes a smaller card today, so update it with the
code. Keep refusing when the app is too old to show the card. An `Approved<T>` type for every approval was dropped: most
of the history cited for it was about rechecking targets, which such a type doesn't solve.

**Evidence.** #5316 (the same disclosure class); queue `agent-launch-env-card-omits-size-and-prepare`.

### 7. Cleanup keeps the identity of the host process it adopted

**Problem.** A process Farhelm has adopted is remembered so that Stop and Delete reach that process and no other. Two
handoffs lose it. A failed reconnect keeps the identity but marks the handle as a placeholder, which cleanup reads as
"never adopted" (SUP/hosts/terminal.rs, `unavailable_again`; SUP/service/session_hosts.rs). Reopening a direct agent
passes on the child but not the host (SUP/service/core/direct_agents.rs, about 3901; SUP/direct_agent/runtime.rs,
`start`).

**What goes wrong.** Usually nothing, because Delete settles the host again from its launch record. The visible failure is
a direct agent whose Delete or Restart keeps being refused. In rare cases the original process survives, or another
process with the same socket argument is signalled. We found no ordinary way to reach that last one. This is why the
reviewers ranked it so differently, and Astra lowered its view of the risk in round 2.

**Change.** Record "adopted" separately from "currently reachable", confirm that the remembered process has ended, and
pass the adopted host through reopen. Don't just flip `is_placeholder`: teardown relies on it to settle the socket again.
Rule: R-FYA95.

**Evidence.** #5548; queue `readoption-placeholder-drops-adopted-process`, `reopened-direct-runtime-drops-adopted-process`,
`failed-direct-restart-drops-pinned-child`.

### 8. A new host state can't be silently allowed

**Problem.** Three checks that decide whether setup or update may run end in a catch-all that says yes
(HELM/provisioning/service.rs, about 3611-3690). A new host state is allowed until someone remembers to add it. #4942 was
exactly this: setup and update ran against an environment awaiting a retried deletion.

**Change.** List the allowed states, about 30 lines. Keep the three decisions separate (R-C4QBW, R-WP8W5). No
repository-wide lint.

### 9. Farhelm's own Codex arguments survive a `--`

**Problem.** If Custom flags for Codex contain a bare `--`, Farhelm's own options and the resume selector land after it,
and Codex reads them as text (HELM/launches.rs, about 674-693 and 1052).

**Change.** Put Farhelm's arguments before the user's delimiter, and check whether the same applies to Muse. Refusing `--`
would be simpler but contradicts R-QTED7. Decide what happens to launches already stored (R-B6R2W).

**Evidence.** #5021 was the same bug for Antigravity; queue `codex-custom-bare-ddash-swallows-args`.

### 10. Bulk Stop and suspend rechecks the original selection

**Problem.** If a selected session drops out of view or is unmarked while the app reads host activity, its host should be
left alone. The check for that compares the narrowed selection with itself, so it always passes
(GUI/session_list/bulk_environment.rs, `after_activity` then `send_environments`). The host is then suspended with that
session frozen instead of stopped. A working agent left behind still causes a question, so the quiet case is an idle one.

**Change.** Compare with the selection as first pressed, in both the quiet path and the question. This is new code from
the last few days, so it is cheap to fix now. One shared pipeline for single and bulk actions was dropped: eligibility is
already shared (#5814) and the rest differs on purpose.

**Evidence.** Queue `bulk-stop-suspend-skips-require-complete-stops`.

### 11-15. Small fixes worth doing as a batch

- **11. Emptying a host's checkout Trash should hold off idle suspend.** HELM/sessions.rs, `delete_checkout_trash`,
  doesn't take the activity guard its neighbours take, so a sandbox can be suspended part way through. Guard the task that
  owns the request. Moving the guard into the client was dropped, because it can't cover multi-step work and one
  misclassified request could keep a billed sandbox awake. Queue `delete-checkout-trash-missing-idle-guard`.
- **12. Dictation in a terminal should go where the user pressed Send.** The guard is built after the recording has
  drained, so it can't notice anything that changed in between. Capture it at Send. GUI/voice/controller.rs,
  GUI/terminal/attached.rs `voice_attach`. Queue `terminal-voice-guard-after-drain`.
- **13. A held link press in a terminal should be cancelled by a tab switch, an outside press or another button.** The
  transcript already does this and the terminal doesn't (#5520 was the same drift the other way). Add the cancels, don't
  build a shared lifecycle. GUI/terminal/set.rs `show_tab`, GUI/terminal/attached.rs. Queue
  `terminal-tab-switch-preserves-link-press`, `terminal-ignores-non-left-release-and-outside-press`.
- **14. Restart with should require the offer the user saw, as Replace with does.** GUI/launcher/view.rs `shown_consent`.
  The reviewers disagree, see below. Queue `restart-with-skips-presentation-guards`.
- **15. Configuration import should bound decompression and refuse host IDs of zero or less.** Only a crafted or corrupt
  file can hit this, so it is hardening at a trust boundary (R-XQSR9). The queue's claim that one oversized template can
  stop the app loading looks wrong: a 32 MiB cap per collection catches it first. HELM/store/config_bundle.rs.

## A decision to make, separate from the list

**Should each prompt to a direct agent carry an ID from the app?** Today the app works out which prompt an answer belongs
to by comparing text, attachments and order (GUI/direct_agent/view.rs, `settle_in_flight`, `reached_the_supervisor`,
`bind_run`), and two identical prompts can be confused. R-A70GF accepts those gaps. About seven queue entries come from
this, but only #5652 clearly fits in the fix history.

An ID would be a protocol change, and it can't recover what trimming or `/clear` erased, so part of the uncertainty
handling stays. Opus would leave it off because the Codex plan (`efforts/direct-agent-experience.md`) already uses a
client message ID. That ID runs between the supervisor and Codex, though, and doesn't by itself fix the step between the
app and the supervisor. Astra would decide it now. My view: decide before building the direct Codex driver, since that is
when the message format is cheapest to change. If item 2 also changes the saved format, make it one change.

## Where the reviewers still disagree

- **Restart with (14).** Opus would drop it: R-XRNS6's detail names only Replace with as a launch that retires a session,
  and the consent used is the one that was drawn. Astra ranks it fifth: R-6S5D7 makes "Stop and restart" the confirmation
  for stopping a working agent. Both readings hold up. I kept it as a small fix because it is cheap and stops a working
  agent with settings the user hasn't seen. The maintainer should settle the rule.
- **Grok's last report.** If Grok saves its files while Farhelm is checking the final Stop report, twice in a row, Restart
  isn't offered although the conversation exists (SUP/agent_kind/grok/evidence.rs, `at_admission`). Astra raised it and
  then withdrew it, since tests and comments show it is deliberate. Opus found no record of the loss being accepted and
  would put the report back for another try. I left it off: no user report and unknown likelihood. Reopen it if someone
  hits it.
- **Rank of 7 and 10.** Explained in the items.

## Suggested order

1. Items 1, 8 and 11, then 9 and 10. Independent and small.
2. Item 3, and item 5 at any time.
3. Item 2, after measuring how often agents ask before reporting a tool start.
4. Items 4 and 7 back to back, since both change what survives when a direct agent's host goes away.
5. Item 6 when its spec change is agreed. The rest of the batch whenever convenient.

## Considered and dropped

| Idea | Why not |
|---|---|
| Split SUP/service/core.rs | Large, but its fixes don't trace back to its size. About 24k of its 42k lines are tests. |
| One type for "still the same host" across the helm | The checks differ on purpose (R-S5F87). One type would reject valid reconnects. |
| Compare the fake ACP agent with recorded traffic | Recording only message shapes misses the best example, #5596, where values changed. |
| Track settings-form errors by edit, not by value | Real but minor, with no incident. |
| Start migration tests from frozen database dumps | No migration bug found in the fix history, and dumps need upkeep too. |
| Move the 17k test lines out of HELM/provisioning.rs | Prevents nothing. |
| More sharing between terminal and direct restart cleanup | `efforts/failed-restart-cleanup.md` already concluded against it. |
| One enum for terminal and direct sessions; a clear-stage state machine in the ACP driver | Large changes for little history. |
| Flake primitives | No open flakes. |
| Shared import and live validators | Import skips the live checks on purpose (R-WQSFF, R-7K330, R-GAE06). |

One thing outside the scope: several release candidates failed on tests that no run had covered since landing (0.47 rc.3
and rc.7; 0.48 rc.1, rc.3, rc.5 and rc.7). That is a process question, not a code one.

## Maintainer decisions, 2026-12-22

Both open questions were answered yes, after the list above was written. These win over anything above that disagrees.

- **Restart with (14)** ignores a press aimed at an offer the user hasn't been shown, as Replace with does. The rule in
  R-XRNS6 and its detail need to say so.
- **Prompt IDs** are in scope as item 16. Each prompt carries an ID from the app, and the supervisor names it in its
  answers and history. That closes the R-A70GF gaps that come from matching by content. What trimming or `/clear` erased
  stays uncertain. Do it after item 2 and before the direct Codex driver.
