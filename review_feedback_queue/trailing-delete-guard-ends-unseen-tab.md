# A Delete whose prompt, or skipped click, showed a running agent and no terminal tabs still ends a tab opened after that frame, because no guard says "no tabs"

Reviewed commit: b2d540a8dacfb94140e5eb0927d78e447ce46111

## TLDR

When you delete a session whose agent is running and whose row shows no shell tabs, Farhelm authorizes ending everything
in it, not just what you were shown. If a shell tab appears after the row was drawn, the Delete ends that tab too and
never says so. This happens whether the Delete asked (the question named only the agent) or ran on the first click with
Skip session confirmations on. The spec says such a Delete should be refused and asked again.

## Details

- Code: delete::guard (delete.rs:86-94) maps NothingAlive only to an ended agent with no tabs, AgentEnded to an ended
  agent with tabs, and every agent that has not ended (or whose status is unknown) to DeleteGuard::Unconditional,
  whatever the row showed about tabs. The protocol has no variant to express "agent may be stopped, refuse if any tab is
  open": farhelm-proto/src/lib.rs:2962-2970 defines only Unconditional, AgentEnded and NothingAlive. delete::command
  then adds no flag for it (delete.rs:335-343), and send_delete (delete.rs:360) sends that request. The question freezes
  that guard at the press (delete.rs:282-300) and does not reword while it is open (ask_about_row, menu.rs:642-676, uses
  plain ask/ask_anchored, not ask_rewordable). The same guard is reused by single Replace (replace.rs:137, 261), bulk
  Delete (bulk.rs:318, 323) and bulk Restart/Replace's Replace (bulk.rs:453).
- Spec: R-MSEN9 and R-7KJS4 (the old "Confirmed 2026-10-01" paragraph): "a destructive confirmation authorizes only what
  the prompt the user answered said would happen ... never a state the user was not shown. When the session setting
  skips a prompt, the click authorizes only the state the screen showed, under the same guards. The request carries the
  matching precondition, and the supervisor refuses, at the moment it acts, when the session has more alive than that."
  The only accepted race is narrower: "Accepted: a terminal tab opened between a prompt that named open tabs (alone, or
  together with stopping the agent) and the click is closed with the others". A prompt or click that showed no tabs
  falls outside it. Stop does have this precondition ("a Stop whose click showed no tabs is refused if any tab is open",
  and R-X4PSX's bulk "separate no-tabs precondition"); Delete and Replace do not. One counter-reading: the spec's list
  of Delete/Replace refusals names only the nothing-alive and tabs-only prompts, and someone could read that list as
  exhaustive. But the explicit "Accepted" carve-out would then be pointless for this case, so I read it as a gap, not an
  acceptance.
- Route (source): only the GUI opens tabs (helm POST /api/sessions/{id}/tabs, lib.rs:922-924; no CLI command found in
  crates/farhelm/src), and a helm takes one UI at a time (R-JF0J0). The reachable route is therefore the GUI's own tab
  request racing the Delete. For example, with Skip on, a Mac user presses Cmd+T and then Cmd+W before the new tab is
  listed and shown: Cmd+W finds no shell tab shown, so it reaches the header Delete (main_view.rs:190-203), and the
  drawn row lists no tab, so asks_despite_skipping is false and the Delete goes with Unconditional. With confirmations
  on, a New terminal request still in flight when the question opens lands while the question is up, and Confirm sends
  Unconditional. In both cases the tab ended is one the user had just asked for. Neither sequence was executed.
- Fix: add a DeleteGuard variant (e.g. a no-tabs guard that refuses while any tab is open but stops the agent) with its
  query flag in delete::command and the supervisor's check (farhelm-supervisor core.rs:13705-13780 handles the existing
  ones), and send it from guard() for a row whose agent has not ended and that lists no tab. That is a protocol change.
  Then update the NOTE at delete.rs:273-276, which currently presents the behavior as intended. Verify by reading
  guard() against the R-9BG71 refusal list and by a supervisor test that a no-tabs Delete is refused once a tab is open.

Reviewer revision notes: Revision (second event: corrects the function named for delete.rs:335-343). Reclassified from
candidate to finding after the independent drop check. My earlier basis ("judged from the row as drawn") settles only
whether Delete asks, not what the request authorizes. The commissioner's lead 2 (the same gap with confirmations on) is
the same defect and is folded in here, so it has no separate record.

### Triage notes

- Recorded bucket: `highest`. The reviewer first set this aside as spec-accepted; the independent drop check disagreed
  (R-MSEN9 lets a skipped or confirmed Delete end only what the screen showed, and R-7KJS4 accepts an extra tab only
  after a prompt that named open tabs), and the reviewer then recorded it, folding in the consultant's lead that the
  same gap applies with confirmations on. The reviewer suggested other, with high arguable, because the only shipped
  route it found ends a shell tab the same user opened moments earlier. Recorded as highest because the bucket is
  uncertain and the consequence is harm beyond what a destructive action's confirmation showed, which
  review_feedback_queue/AGENTS.md, "Priority buckets", keeps in highest; triage can lower it if no route to a tab
  holding real work exists. The behavior predates the range; 52fec2470f documented it in a NOTE (delete.rs:273-276).
- Suggested bucket (reviewer): other, with high arguable. Its class is process loss beyond what a destructive
  confirmation said, which the bucket rules keep in highest whatever the staleness. But the only route I could establish
  in shipped code ends a shell tab the same user requested moments earlier, which holds no work yet and is recreated in
  a moment. It would move to highest if a shipped route lets a tab with real work appear unseen between the drawn frame
  and the press: a second UI, a CLI or agent command that opens tabs, or a listing that lags a tab's creation for long
  enough for it to be used. I found none.
- Confidence: confirmed for the code behavior (source: delete.rs:86-94, proto lib.rs:2962-2970). Likely for the spec
  violation; the unverified premise is that the spec's general "more alive than that" rule, not its enumerated list,
  governs the running-agent, no-tabs case.
- possible_cover: none known. 52fec2470f's NOTE at delete.rs:273-276 records the behavior as a known consequence, which
  may mean the maintainer considered it.
- proposed_drop: none

### Provenance

Trailing code review of `dbb153ec94149a598a747af8ab306a3df0514641..b2d540a8dacfb94140e5eb0927d78e447ce46111` (run
`ef8bcf48-a7d4-4d80-9e04-457b0ff30acc`), Claude Code `claude-opus-5-5` at high effort under persistent-review.

- g10/c1 (finding), group g10 "Session list menus: delete with open tabs, marked menu focus", findings log line 10.

## Additions from the trailing review through 0707b891

Reviewed commit for this section: 0707b8918569d7e6cbfe7be26310413179fc1784

Two reviewers of the next trailing review (`b2d540a8..0707b891`, run `bfc60e63-3574-41fe-ad2f-3f5afa0bed46`) found the
same gap independently. The code is unchanged; at that tip the anchors above moved by one or more lines: `guard()` is
delete.rs:87-95, the `DeleteGuard` enum is farhelm-proto/src/lib.rs:2999-3007 (its doc comment starts about line 2980),
and the NOTE is delete.rs:271-276. What they add to the record above:

- Another reading of the spec text. R-MSEN9 now says "R-A4QZ1 is the one exception" to answering only what the screen
  showed, while R-7KJS4 accepts a second exception (a tab opened after a prompt that named open tabs). So the spec
  contradicts itself as well as missing this case; a fix either adds the no-tabs guard or widens R-7KJS4 and drops "the
  one exception" (p03/f13).
- Another GUI route: a remembered tab restored after the render the Delete answered, the same class of race e43637614
  fixed for the close-tab chord (p03/f13). Not traced in source.
- A wider claimed route, unverified. m02/f5 says another client, the command line or an agent can open a tab on the
  session while the question is up, and cites R-9BG71's Why ("the command line and agents act on sessions while a GUI is
  open") and the helm's open-tab path in crates/farhelm-helm/src/sessions.rs. The earlier record found no CLI command
  that opens tabs and only one UI per helm (R-JF0J0). Nobody checked which clients can reach that helm path; if one can,
  the route reaches tabs holding real work and the `highest` bucket would no longer be uncertain.
- The asked case is wider than the NOTE says: the question is built once from the snapshot and never reworded, so a tab
  opened at any point while it is open is covered by its frozen wording (m02/f5).

Bucket suggestions from these reviewers: high, arguably highest (m02/f5); high (p03/f13). The recorded bucket stays
`highest` for the reasons in the triage notes above. The independent drop check of this run agreed that this item covers
both records on condition that it is extended with the points above.

### A single-session Delete (or skipped Replace) of a live agent that showed no terminal tabs closes a tab opened after the screen was drawn, against R-MSEN9, with no precondition to refuse it and no accepted gap in the spec.

Reviewer record `m02/f5` (finding); location: crates/gui/farhelm-gui/src/session_list/delete.rs:275.

Reviewer's TLDR: When the user deletes a session whose agent is running and the screen shows no extra terminal tabs, the
question says only 'Still running - deleting kills the agent'. If a terminal tab is opened on that session by another
client, the command line or an agent while the question is open (or, with Skip session confirmations on, between the
last frame and the click), confirming closes that tab and kills everything running in it. The user was never shown the
tab. Stop refuses in the same situation; Delete and Replace do not.

- The promise: CONTRACT/destructive-consent.md R-MSEN9 (:67-75): 'the answer applies to the wording on screen at the
  click, never to a state the user was not shown. When Skip session confirmations skips a prompt, the click authorizes
  only the state the screen showed, under the same guards (R-9BG71).' R-T55JR (summary :23-24): a destructive prompt
  names the processes still running and says which ones the action would stop.
- The guards: R-9BG71 (:83-110) gives Stop 'a Stop whose click showed no tabs is refused if any tab is open', and
  Delete/Replace preconditions only for 'nothing alive' and 'only tabs'; a Delete or Replace that warned the agent was
  running gets none. Its Why says 'these races are reachable in ordinary use because the command line and agents act on
  sessions while a GUI is open'. The only accepted tab race is R-7KJS4 (:130-136): 'a tab opened after such a prompt was
  shown is closed without its own consent', limited to a prompt 'that named open tabs'. So the no-tabs-shown case is
  neither guarded nor accepted.
- The code: session_list/delete.rs:87-95 guard() returns DeleteGuard::Unconditional for any agent not ended;
  delete.rs:271-276 states the gap in a code comment: 'A tab opened elsewhere between that frame and the press is ended
  without a question, since a skipped Delete of a running session sends no guard that tabs could fail.' The asked case
  is wider than the comment says: the single-session question is built once from the snapshot (delete::begin, :282-305)
  and never reworded (Prompt::reword is called only from session_list/bulk.rs:1264), so a tab opened during the whole
  time the question is open is also covered by the frozen 'Still running' wording and the Unconditional guard. The
  protocol cannot express the missing precondition: farhelm-proto/src/lib.rs:2980-3007 DeleteGuard has Unconditional
  ('Nothing refuses'), AgentEnded and NothingAlive only. The skipped row Replace uses the same delete::guard
  (session_list/replace.rs:261), and bulk Replace with confirmations skipped too (bulk.rs:452).
- Which is wrong: the rule's consent model (tabs as separately consented, as Stop's no-tabs precondition and the
  AgentEnded guard show) suggests the code and protocol are missing a guard, for example an 'agent may run, no tabs'
  level matching Stop's. If the maintainer considers the window too narrow to matter, the spec should say so as an
  accepted gap beside R-7KJS4 instead of leaving it in a code comment.
- Verify: read R-MSEN9, R-9BG71 and R-7KJS4 together with delete.rs:87-95 and :271-305 and the DeleteGuard enum.

Reviewer's suggested bucket: high, arguably highest. It kills processes in a tab the user never saw (process loss
without consent), but only when another actor opens a tab on a session the user is deleting while its agent runs, and
the user did consent to ending that session's agent and process tree.

Confidence: confirmed from source and spec; I did not establish which clients can open a tab on another client's session
(the helm has an open-tab path in crates/farhelm-helm/src/sessions.rs), which R-9BG71's own Why treats as reachable.

proposed_drop: none

possible_cover: the interface groups reviewing CONTRACT/destructive-consent.md or the helm/supervisor Delete path may
report the missing guard; the code comment at delete.rs:275-276 shows the authors knew of the skipped case.

### Delete and Replace consent leaves one case without a precondition: the prompt (or skipped prompt) showed a running agent and no tabs, yet the supervisor closes any terminal tab open when it acts.

Reviewer record `p03/f13` (finding); location: CONTRACT/destructive-consent.md:18-28,83-96;
crates/gui/farhelm-gui/src/session_list/delete.rs:84-95.

Reviewer's TLDR: The consent part promises that a confirmed (or confirmation-skipped) Delete or Replace does only what
the screen showed, with the single exception of an exited program's leftover background jobs, and accepts closing an
extra tab only when the prompt already named open tabs. In fact, when the screen showed the agent running and no
terminal tabs, the request carries no condition at all, so a terminal tab that opened after that render (and every
program in it) is killed by the Delete without the user having been told about any tab. Stop has a separate no-tabs
precondition for exactly this; Delete and Replace do not, and the spec neither specifies one nor accepts the gap.

GUI guard choice: crates/gui/farhelm-gui/src/session_list/delete.rs:84-95 guard(): nothing alive -> NothingAlive; ended
agent (with tabs) -> AgentEnded; agent not ended or unknown -> Unconditional, whatever the row's tab count. The question
is built from the activated control's snapshot row and the frozen guard (delete.rs:284-305 begin, 160 question), and its
wording (consequence/with_tabs, delete.rs:101-140) names no tabs when the row showed none. Wire:
crates/farhelm-proto/src/lib.rs DeleteGuard doc (~2985-3000): 'Unconditional: a prompt that warned the agent was
running. Nothing refuses.' So the supervisor tears down the agent and every open tab. Replace uses the same guards
(session_list/replace.rs:127, 520-527). Spec: CONTRACT/destructive-consent.md R-MSEN9 (:18-19, detail :68-75)
'authorizes only what the prompt on screen at the click said ... never to a state the user was not shown ... R-A4QZ1 is
the one exception'; R-9BG71 (:83-96) lists the refused cases and has none for 'agent running, no tabs shown'; R-7KJS4
(:27-28, :130-134) accepts closing a later tab only 'between a prompt that named open tabs and the click'. Compare Stop:
R-9BG71 'a Stop whose click showed no tabs is refused if any tab is open', and R-X4PSX's separate no-tabs precondition
for bulk Stop. Reachability: tabs are opened through this GUI (one GUI at a time), so the window is a tab opened, or a
remembered tab restored, after the render the Delete answered (the same class of race e43637614 fixed for the close-tab
chord); with Skip session confirmations on, R-PAD9D's 'open tabs ask even then' rests on the same possibly stale row and
its Unconditional request then deletes the session and the new tab at once. Migration: the old text
(spec-lore/frozen/SPEC.md:2393-2410) had the same case list and the same narrow acceptance, so this predates the
migration; the new R-MSEN9 sentence 'R-A4QZ1 is the one exception' is also contradicted by R-7KJS4 itself. Fix: either
add a no-tabs condition to Delete/Replace when the shown row had no tabs (as Stop has; it would need a protocol
addition), or widen R-7KJS4's acceptance to 'a prompt that named a running agent or open tabs' and drop 'the one
exception' from R-MSEN9. Verify by reading the cited lines; no execution needed.

Reviewer's suggested bucket: high. It is unconsented process loss (a terminal tab's shell and programs), which leans
highest, but the window needs a tab opened or restored in the same GUI after the render the user answered, and the tab
is new, so the work at risk is small; between high and highest I chose high for that narrow reachability.

Confidence: likely. Source-confirmed: the guard has no tab condition for this case and the supervisor closes tabs under
Unconditional. Unverified premise: how often a tab can appear for the session while its Delete question is on screen or
before a skipped Delete's row catches up (prompt modality and listing latency were not traced).

proposed_drop: none

possible_cover: possibly an existing TODO/queue item on Delete consent or R-PAD9D races; none known to me.
